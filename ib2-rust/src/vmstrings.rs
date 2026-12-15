//! The Lua-side VM template, copied byte-for-byte from
//! `IronBrew2/Obfuscator/VM Generation/VMStrings.cs`.
//!
//! Placeholders (`XOR_KEY`, constant types, instruction slots including
//! `OP_TAG`/`OP_MODE`, and `[ARITHMETIC_HELPER]`) are substituted by `vmgen.rs`.
//!
//! `BITXOR` is the one piece that is *not* byte-identical: upstream's
//! fallback XOR loop only ran while both operands were positive, so on a stock
//! Lua 5.1 without the `bit` library every `gBits*` reader decoded garbage.
//! The port keeps the `bit` fast path and replaces the fallback with a total
//! implementation (see `BITXOR` at the end of this file).

pub const VMP1: &str = r#"
[S0]=function(s)
-- Stage 1: bit extraction. A tiny helper of its own so the read path is not
-- one long function that a reader can follow from top to bottom.
[F_gBit]=function(Bit, Start, End)
	if End then
		local Res = (Bit / 2 ^ (Start - 1)) % 2 ^ ((End - 1) - (Start - 1) + 1);
		return Res - Res % 1;
	else
		local Plc = 2 ^ (Start - 1);
		return (Bit % (Plc + Plc) >= Plc) and 1 or 0;
	end;
end;
-- Stage 2: the bit readers. `Pos` lives on `s` now, because the readers are
-- separate closures rather than siblings in one body.
[F_Pos]=0;
[F_gBits8]=function()
	local F = [F_BitXOR]([F_gb]([F_Pos]), XOR_KEY);
	[F_Pos] = [F_Pos] + 1;
	return F;
end;
[F_gBits16]=function()
	local W, X = [F_gb]([F_Pos]), [F_gb]([F_Pos] + 1);
	W = [F_BitXOR](W, XOR_KEY)
	X = [F_BitXOR](X, XOR_KEY)
	[F_Pos] = [F_Pos] + 2;
	return (X*256) + W;
end;
[F_gBits32]=function()
	local W, X, Y, Z = [F_gb]([F_Pos]), [F_gb]([F_Pos] + 1), [F_gb]([F_Pos] + 2), [F_gb]([F_Pos] + 3);
	W = [F_BitXOR](W, XOR_KEY)
	X = [F_BitXOR](X, XOR_KEY)
	Y = [F_BitXOR](Y, XOR_KEY)
	Z = [F_BitXOR](Z, XOR_KEY)
	[F_Pos] = [F_Pos] + 4;
	return (Z*16777216) + (Y*65536) + (X*256) + W;
end;
[F_gFloat]=function()
	local Left = [F_gBits32]();
	local Right = [F_gBits32]();
	local IsNormal = 1;
	local Mantissa = ([F_gBit](Right, 1, 20) * (2 ^ 32)) + Left;
	local Exponent = [F_gBit](Right, 21, 31);
	local Sign = ((-1) ^ [F_gBit](Right, 32));
	if (Exponent == 0) then
		if (Mantissa == 0) then
			return Sign * 0;
		else
			Exponent = 1;
			IsNormal = 0;
		end;
	elseif (Exponent == 2047) then
		return (Mantissa == 0) and (Sign * (1 / 0)) or (Sign * (0 / 0));
	end;
	return [KEY5](Sign, Exponent - 1023) * (IsNormal + (Mantissa / (2 ^ 52)));
end;
[F_gSizet]=function() return [F_gBits32]() end;
[F_gInt]=function() return [F_gBits32]() end;
[F_gString]=function(Len)
	local Str;
	if (not Len) then
		Len = [F_gSizet]();
		if (Len == 0) then return ''; end;
	end;
	Str = {}
	for Idx = 0, Len - 1 do Str[Idx + 1] = [KEY1]([F_gb]([F_Pos] + Idx)) end
	Str = [KEY3](Str)
	[F_Pos] = [F_Pos] + Len;
	local FStr = {}
	for Idx = 1, #Str do
		FStr[Idx] = [KEY1]([F_BitXOR]([KEY0]([KEY2](Str, Idx, Idx)), XOR_KEY))
	end
	return [KEY3](FStr);
end;
[F__R]=function(...) return {...}, [KEY9]('#', ...) end
"#;

pub const DESER: &str = r#"
[S1]=function(s)
-- Stage 1: the recursive driver.
local function Deserialize()
	local Instrs = {};
	local Functions = {};
	local Lines = {};
	local ConstCount = [F_gBits32]()
	local Consts = {}
	for Idx=1, ConstCount do
		local Type = [F_gBits8]();
		local Cons;
		if(Type==CONST_BOOL) then Cons = ([F_gBits8]() ~= 0);
		elseif(Type==CONST_FLOAT) then Cons = [F_gFloat]();
		elseif(Type==CONST_STRING) then Cons = [F_gString]();
		end;
		Consts[Idx] = Cons;
	end;
	-- The constant pool travels with the chunk: a shared `s.Const` would be
	-- overwritten by the last nested function deserialised, and every outer
	-- function's constants would then be read from the wrong table.
	-- Chunk[6] is the initial VM mode; Chunk[7] maps block-entry PCs to modes.
	local Chunk = { Instrs, Functions, nil, Lines, Consts, nil, nil };
"#;

/// The chunk steps, in the shuffled order they are read in. `Instructions` is
/// the long one and is emitted from `vmgen.rs`.
pub const DESER_STEP_END: &str = r#"
	return Chunk
end;
[F_Deserialize] = Deserialize
end;
"#;

pub const VMP2: &str = r#"
[S2]=function(s)
[ARITHMETIC_HELPER]
-- Stage 1: unpack the chunk. Stage 2 is the anonymous closure it returns, and
-- stage 3 is the instruction loop inside that closure.
local function Wrap(Chunk, Upvalues, Env)
	local Instr  = Chunk[1];
	local Proto  = Chunk[2];
	local Params = Chunk[3];
	local Const = Chunk[5];
	local VmMode = Chunk[6];
	local ModeTransitions = Chunk[7];
	-- Stage 2: split the call arguments into the register file and the vararg
	-- area. Named so the interpreter closure below stays short.
	local function spread(Args, PCount, Params)
		local Vararg, Stk = {}, {};
		for Idx = 0, PCount do
			if (Idx >= Params) then
				Vararg[Idx - Params] = Args[Idx + 1];
			else
				Stk[Idx] = Args[Idx + 1];
			end;
		end;
		return Vararg, Stk
	end
	return function(...)
		local Instr  = Instr;
		local Proto  = Proto;
		local Params = Params;
		local _R = [F__R]
		local InstrPoint = 1;
		local Top = -1;
		-- Stage 3: argument marshalling, split off so the dispatch loop starts
		-- with its tables already populated.
		local Vararg, Stk = spread({...}, [KEY9]('#', ...) - 1, Params)
		local PCount = [KEY9]('#', ...) - 1;
		local Lupvals = {};
		local Varargsz = PCount - Params + 1
		local Inst;
		local Enum;
		while true do
			local NextMode = ModeTransitions[InstrPoint];
			if (NextMode ~= nil) then VmMode = NextMode; end;
			Inst		= Instr[InstrPoint];
			Enum		= Inst[OP_ENUM];
"#;

/// Ends the `Loop` while-true and the `Wrap` closure.
pub const VMP3: &str = r#"
			InstrPoint	= InstrPoint + 1;
		end;
	end;
end;
[F_Wrap] = Wrap
end;
"#;

/// The section that runs the program, and the single entry point.
///
/// `Consts` used to be a local of `Deserialize` that a *second* `Const` at the
/// top of `Wrap`'s closure happened to capture. With every section in its own
/// function body there is no shared lexical scope left, so the table is stored
/// on `s` and read back out. `s[?]` is the section letter for "root".
pub const ENTRY: &str = r#"
[S3]=function(s)
s:[S0]() s:[S1]() s:[S2]()
local C = [F_Deserialize]()
return [F_Wrap](C, {}, [KEY7]())()
end;
"#;

pub const VMP2_LI: &str = r#"
local function Wrap(Chunk, Upvalues, Env)
	local Instr = Chunk[1];
	local Proto = Chunk[2];
	local Params = Chunk[3];
	local Lines = Chunk[4];

	return function(...)
		local InstrPoint = 1;
		local Top = -1;

		local Args = {...};
		local PCount = [KEY9]('#', ...) - 1;

		local function Loop()
			local Instr  = Instr; 
			local Const  = Const; 
			local Proto  = Proto; 
			local Params = Params;

			local _R = _R
			local Vararg = {};

			local Lupvals	= {};
			local Stk		= {};
	
			for Idx = 0, PCount do
				if (Idx >= Params) then
					Vararg[Idx - Params] = Args[Idx + 1];
				else
					Stk[Idx] = Args[Idx + 1];
				end;
			end;
	
			local Varargsz = PCount - Params + 1

			local Inst;
			local Enum;	

			while true do
				Inst		= Instr[InstrPoint];
				Enum		= Inst[OP_ENUM];"#;

pub const VMP3_LI: &str = r#"
				InstrPoint	= InstrPoint + 1;
			end;
		end;

		A, B = _R([KEY12](Loop))
		if not A[1] then
			local line = Lines[InstrPoint] or '?'
			[KEY15]('ERROR IN IRONBREW SCRIPT [LINE ' .. line .. ']:' .. A[2])
		else
			return [KEY10](A, 2, B)
		end;
	end;
end;	
return Wrap(Deserialize(), {}, [KEY7]())();
"#;

pub const BITXOR: &str = r#"[F_BitXOR] = [KEY16] or function(a,b)
    local p,c=1,0
    while a>0 or b>0 do
        local ra,rb=a%2,b%2
        if ra~=rb then c=c+p end
        a,b,p=[KEY6]((a-ra)/2),[KEY6]((b-rb)/2),p*2
    end
    return c
end
"#;
