//! The Lua-side VM template, copied byte-for-byte from
//! `IronBrew2/Obfuscator/VM Generation/VMStrings.cs`.
//!
//! Placeholders (`XOR_KEY`, `CONST_BOOL`, `CONST_FLOAT`, `CONST_STRING`,
//! `OP_ENUM`/`OP_A`/`OP_B`/`OP_C`) are substituted by `vmgen.rs`.
//!
//! `BITXOR` is the one piece that is *not* byte-identical: upstream's
//! fallback XOR loop only ran while both operands were positive, so on a stock
//! Lua 5.1 without the `bit` library every `gBits*` reader decoded garbage.
//! The port keeps the `bit` fast path and replaces the fallback with a total
//! implementation (see `BITXOR` at the end of this file).

pub const VMP1: &str = r#"
d=function(s)
local Byte,Char,Sub,Concat,LDExp,Floor,Select=s[1],s[2],s[3],s[4],s[6],s[7],s[10]
-- `gb` and `BitXOR` live further down in this same section, but every reader
-- above needs them, so both are declared first and filled in later.
local gb, BitXOR
local function gBit(Bit, Start, End)
	if End then
		local Res = (Bit / 2 ^ (Start - 1)) % 2 ^ ((End - 1) - (Start - 1) + 1);
		return Res - Res % 1;
	else
		local Plc = 2 ^ (Start - 1);
        return (Bit % (Plc + Plc) >= Plc) and 1 or 0;
	end;
end;
local Pos = 0;
local function gBits32()
    local W, X, Y, Z = gb(Pos), gb(Pos + 1), gb(Pos + 2), gb(Pos + 3);
	W = BitXOR(W, XOR_KEY)
	X = BitXOR(X, XOR_KEY)
	Y = BitXOR(Y, XOR_KEY)
	Z = BitXOR(Z, XOR_KEY)
    Pos	= Pos + 4;
    return (Z*16777216) + (Y*65536) + (X*256) + W;
end;
local function gBits8()
    local F = BitXOR(gb(Pos), XOR_KEY);
    Pos = Pos + 1;
    return F;
end;
local function gBits16()
    local W, X = gb(Pos), gb(Pos + 1);
	W = BitXOR(W, XOR_KEY)
	X = BitXOR(X, XOR_KEY)
    Pos	= Pos + 2;
    return (X*256) + W;
end;
local function gFloat()
	local Left = gBits32();
	local Right = gBits32();
	local IsNormal = 1;
	local Mantissa = (gBit(Right, 1, 20) * (2 ^ 32)) + Left;
	local Exponent = gBit(Right, 21, 31);
	local Sign = ((-1) ^ gBit(Right, 32));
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
	return LDExp(Sign, Exponent - 1023) * (IsNormal + (Mantissa / (2 ^ 52)));
end;
local gSizet = gBits32;
local function gString(Len)
    local Str;
    if (not Len) then
        Len = gSizet();
        if (Len == 0) then return ''; end;
    end;
    Str = {}
    for Idx = 0, Len - 1 do Str[Idx + 1] = Char(gb(Pos + Idx)) end
    Str = Concat(Str)
    Pos = Pos + Len;
	local FStr = {}
	for Idx = 1, #Str do
		FStr[Idx] = Char(BitXOR(Byte(Sub(Str, Idx, Idx)), XOR_KEY))
	end
    return Concat(FStr);
end;
local gInt = gBits32;
local function _R(...) return {...}, Select('#', ...) end
s.gBits8, s.gBits32, s.gBits16 = gBits8, gBits32, gBits16
s.gFloat, s.gString, s.gSizet, s.gInt = gFloat, gString, gSizet, gInt
s._R, s.gBit = _R, gBit
"#;

pub const DESER: &str = r#"
e=function(s)
local gb, gBit, gBits8, gBits16, gBits32, gFloat, gString, gInt, _R =
      s.gb, s.gBit, s.gBits8, s.gBits16, s.gBits32, s.gFloat, s.gString, s.gInt, s._R
local function Deserialize()
    local Instrs = {};
    local Functions = {};
	local Lines = {};
    local Chunk = { Instrs, Functions, nil, Lines };
	local ConstCount = gBits32()
    local Consts = {}
	for Idx=1, ConstCount do 
		local Type =gBits8();
		local Cons;
		if(Type==CONST_BOOL) then Cons = (gBits8() ~= 0);
		elseif(Type==CONST_FLOAT) then Cons = gFloat();
		elseif(Type==CONST_STRING) then Cons = gString();
		end;
		Consts[Idx] = Cons;
	end;
"#;

pub const DESER_END: &str = r#"
	s.Const = Consts
	s.Deserialize = Deserialize
end;
"#;

pub const VMP2: &str = r#"
w=function(s)
local PCall,Unpack,Select,Setmetatable,GetFEnv,ToNumber =
      s.PCall or pcall, s[11], s[10], s[9], s[8], s[12]
local Const = s.Const
local function Wrap(Chunk, Upvalues, Env)
	local Instr  = Chunk[1];
	local Proto  = Chunk[2];
	local Params = Chunk[3];
	return function(...)
		local Instr  = Instr; 
		local Proto  = Proto; 
		local Params = Params;
		local _R = s._R
		local InstrPoint = 1;
		local Top = -1;
		local Vararg = {};
		local Args	= {...};
		local PCount = Select('#', ...) - 1;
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
			Enum		= Inst[OP_ENUM];
"#;

/// Ends the `Loop` while-true and the `Wrap` closure.
pub const VMP3: &str = r#"
			InstrPoint	= InstrPoint + 1;
		end;
    end;
end;
s.Wrap = Wrap
end;
"#;

/// The section that runs the program, and the single entry point.
///
/// `Consts` used to be a local of `Deserialize` that a *second* `Const` at the
/// top of `Wrap`'s closure happened to capture. With every section in its own
/// function body there is no shared lexical scope left, so the table is stored
/// on `s` and read back out. `s[?]` is the section letter for "root".
pub const ENTRY: &str = r#"
z=function(s)
s:d() s:e() s:w()
local C = s.Deserialize()
return s.Wrap(C, {}, s[8]())()
end;
"#;

pub const VMP2_LI: &str = r#"
local PCall = pcall
local function Wrap(Chunk, Upvalues, Env)
	local Instr = Chunk[1];
	local Proto = Chunk[2];
	local Params = Chunk[3];

	return function(...)
		local InstrPoint = 1;
		local Top = -1;

		local Args = {...};
		local PCount = Select('#', ...) - 1;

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

		A, B = _R(PCall(Loop))
		if not A[1] then
			local line = Chunk[7][InstrPoint] or '?'
			error('ERROR IN IRONBREW SCRIPT [LINE ' .. line .. ']:' .. A[2])
		else
			return Unpack(A, 2, B)
		end;
	end;
end;	
return Wrap(Deserialize(), {}, GetFEnv())();
"#;

pub const BITXOR: &str = r#"BitXOR = bit and bit.bxor or function(a,b)
    local p,c=1,0
    while a>0 or b>0 do
        local ra,rb=a%2,b%2
        if ra~=rb then c=c+p end
        a,b,p=Floor((a-ra)/2),Floor((b-rb)/2),p*2
    end
    return c
end
s.gb = gb
"#;
