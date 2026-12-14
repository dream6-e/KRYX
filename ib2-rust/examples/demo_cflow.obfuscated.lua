
local Byte         = string.byte;
local Char         = string.char;
local Sub          = string.sub;
local Concat       = table.concat;
local Insert       = table.insert;
local LDExp        = math.ldexp;
local Floor        = math.floor;
local GetFEnv      = getfenv or function() return _ENV end;
local Setmetatable = setmetatable;
local Select       = select;

local Unpack = unpack or table.unpack;
local ToNumber = tonumber;
local function inflate(s,n,tbl)
	local Byte, Char, Sub, Concat, Floor = Byte, Char, Sub, Concat, Floor
	local o={};local j=0;local i=1;local L=#s
	while i<=L and j<n do
		local a = Byte(s,i)
		local b = i+1<=L and Byte(s,i+1) or 0
		local c = i+2<=L and Byte(s,i+2) or 0
		local d = i+3<=L and Byte(s,i+3) or 0
		local e = i+4<=L and Byte(s,i+4) or 0
		local f = i+5<=L and Byte(s,i+5) or 0
		local g = i+6<=L and Byte(s,i+6) or 0
		-- codes 0..3 live in bits 0..27 (bytes 0..3)
		local w = a+b*256+c*65536+d*16777216
		-- codes 4..7 live in bits 28..55: the top nibble of byte 3 followed by
		-- bytes 4..6. Keeping it in its own 28-bit word is what makes this
		-- exact in doubles (2^56 would not be).
		local y = Floor(d/16)+e*16+f*4096+g*1048576
		for k=0,7 do
			if j>=n then break end
			local v
			if k<4 then v=Floor(w/2^(7*k))%128 else v=Floor(y/2^(7*(k-4)))%128 end
			j=j+1
			o[j]=v
		end
		i=i+7
	end
	local r={};local p=1
	while p<=n do
		local v=o[p]
		if v==126 then
			r[#r+1]=Char((o[p+1] or 0)*16+(o[p+2] or 0))
			p=p+3
		else
			r[#r+1]=Sub(tbl,v+1,v+1)
			p=p+1
		end
	end
	return Concat(r)
end

local ByteString=inflate('\005\000\000\000 \000\000\000\011J\194;\253$\030\213\174w\145\248V\'\208\n`\000\000\000\022\148\132w\250I<\170]\239"\001\127R\001\000\000\000\000\000&\140\000\000\000\000\000\000\254\007\224\027\000\000\000\000\000\192\192\008\000\000\000\000\000\224d\004\000\000\000\000\000\1361\002\000\000\000\000\000\000\024\001\000\000\000\000\000F\140\000\000\000\000\000\000\000@\000\000\000\000\000\128\014#\000\000\000\000\000@\130\001x\000\000\128\161\011\211"\002(\000\000`\029\018\014\131.L&\212\202\228\000\n\000\000\224\n\189Z\236L\206\159X\000\000\000\128\024\000\000\000\000\000\000b\012\000\000\000\000\000\000\000\004\004\000\000\000\000@\168\000\000\000\004\000\000 \208\000\001@\000\000\000\000 \000\000\000\000\000\000\0007\000\000\000\000\000\000\000. \000\152\000\000\000B\009\128\0004\000\000\000\161\004h\000\004\000\000\1280\002\008\000\015\000\000@\024\001\030\000\001\000\000 \148\000\007\192\001\000\000\016\154\000\005@\001\000\000\008\009\192\0040\001\000\000\132\004\000\002\128\000\000\000\128\001\016\000@\000\001\000!\001@\000\022\000\000\128\144\0004\000\002\000\000@H\000\004\000\007\000\000 $\000\015\128\000\000\000\008,\128\006@\011\008\000\008\009\128\002 \000\000\000\000\015`\002\008\000\000\000B\002\000\001\008\000\000\128\192\007P\000\176\128\000\128\144\0008\000\002\000\000\000\240\000(\128\000\000\000 $\000"\128\000\000\000\008\014\000\007\224\n\008\000\000&@\001\016\000,\000\000\007\192\000\008\0004\128\195\002P\000d\000\001\128\001 \160\000\000\128\012 \000\136\132\001\008\000\002 \000\000\n\128\002 \000X\000\000\014\128\001\016\000h\000\135\013\160\000 \001\002\000\003@\192\001\000\000$@\000 \192\001\000\000" \000\136\204\000\008\000\002 \000\000\026\128\002 \000X\000\000&\128\001\016\000h\000\135-\160\000x\001\002\000\003@\192\001\000\000/@\000\016)\003\016\000\004@\000\016\216\000\014\000\007\016\000\008`\000\005`\003\008\000"\002\128\002p\000P\000\149\'@\001(\002\002\128\005@`\006\000\000E@\000\016\153\002\016\000\004@\000\016\192\000\013\000\020\016\000\000 \000\000\000\000\000\000\0007\000\000\000\000\000\000\004\017\160\001\016\001\000\000B\002 \000h\000\000\000 \011x\000\016\000\000\128\144\000\028\000\005\000\000@H\000\020\000\007\000\000\000D\001\013\128\002\016\000\000\000\000\000 \000\000\000*]\128\002`\004\004\000\011\128@\006\000\000\140\128\000@@\001\000\000o@\000 \192\001\000\0008 \000\168\128\000\n\192\017\016\000,\000\130\007\000\0008\002\002\000\129\012\000\000\196\001\001\128\128\003\000\000\228\128\000\160\194\000(\000\022@\000\176\000\008\006\000\000\192\002\008\000\004\003\000\0000\007\004\000\130\001\000\000\160\003\002\000\193\000\000\000\212\001\001\192\129\n(\000>\128\000\192\000\016\012\000\000\192\007\016\000\008\006\000\000\192\014\008\000\004\003\000\000p\007\004\000\130\001\000\000\192\003\002\128C\nP\000 \001\001\128\001 \024\000\000\000$ \000\016\012\000\000@\030\016\000\008\006\000\000@\015\008\000\014\008@\001p\001\004\000\006\128`\000\000\000.\128\000@0\000\000\000{@\000 \024\000\000\000> \000\016\012\000\000@\031\016\000\028\208\128\002 \009\008\000\012\000\193\000\000\000$\001\001\128`\000\000\000\252\008\005 \000\016\012\000\000\128\031\177\000\004\000\135\013\160\000`\001\002\000\003@0\000\000\000,@\000 \024\000\000\000?\130\001\008\000\004\003\000\000\224G4\000\001\128`\000\000\000\252\008\007 \0008\\\000\005\128\018\016\000\024\000\130\001\000\000P\002\002\000\193\000\000\000\248\019\000@\000 \024\000\000\000\127"\000\008\000\0145@\001\128\001\004\000\006\128`\000\000\0000\128\000@0\000\000\000\254\132\000\016\000\008\006\000\000\192\159\024\000\002\000\193\000\000\000\248\019\004@\000p\008\000\n\128% \0000\000\004\003\000\000\176\004\004\000\130\001\000\000\240\'\012\128\000@0\000\000\000\254\196\001\016\000\028\022\128\002\128\009\008\000\012\000\193\000\000\0000\001\001\128`\000\000\000\252\137\004 \000\016\012\000\000\128?\161\000\004\000\130\001\000\000h\003\002\000\193\000\000\000\156\001\001\128`\000\000\000t\128\000@0\000\000\000^@\000 \024\000\000\000\020 \000\016\012\000\000\128\009\016\000\008\006\000\000\128\000\008\000\004\003\000\000\160\002\004\000\130\001\000\000`\000\002\000\193\000\000\000t\000\001\128`\000\000\000:\128\000@0\000\000\000)@\000 \024\000\000\000\026 \000\016\012\000\000\000\025\016\000\008\006\000\000\160\006\008\000\004\003\000\000\208\000\004\000\130\001\000\000X\001\002\000\193\000\000\000|\000\001\128`\000\000\0006\128\000@0\000\000\0006@\000 \024\000\000\000\016 \000\016\012\000\000@\007\016\000\008\006\000\000 \013\008\000\004\003\000\000@\002\004\000\130\001\000\000@\000\002\000\193\000\000\000\168\001\001\128`\000\000\000\128\128\000@0\000\000\000 @\000 \024\000\000\128\025 \000\016\012\000\000\000\011\016\000\008\006\000\000@\007\008\000\004\003\000\000\224\006\004\000\130\001\000\000\136\001\002\000\193\000\000\000H\001\001\128`\000\000\000B\128\000@0\000\000\000\024@\000 \024\000\000\000+ \000\016\012\000\000@\021\016\000\008\006\000\000@\008\008\000\004\003\000\000\016\004\004\000\001\000\000\000\000\000\000\001\000\000\000\136\000\000\128\000\000\000\000\000\000\000\000\000',1667,'\000\001\004\019\018\015\016\006\002\028\007\n@\003\011\005\009 _\008\012&IWis\014\026\0304CNRo\013\024(+3ABDFT`nru!"\')*-.29:KLMOSX[amptvwz\131\137\143\149\152\017\020\021\022\023\025\027\031#,/015678>?EGHJPUVY\\]bcdfkxy{|}~\127\128\129\130\132\133\134\135\136');
local BitXOR = bit and bit.bxor or function(a,b)
    local p,c=1,0
    while a>0 or b>0 do
        local ra,rb=a%2,b%2
        if ra~=rb then c=c+p end
        a,b,p=Floor((a-ra)/2),Floor((b-rb)/2),p*2
    end
    return c
end


local function gBit(Bit, Start, End)
	if End then
		local Res = (Bit / 2 ^ (Start - 1)) % 2 ^ ((End - 1) - (Start - 1) + 1);
		return Res - Res % 1;
	else
		local Plc = 2 ^ (Start - 1);
        return (Bit % (Plc + Plc) >= Plc) and 1 or 0;
	end;
end;

local Pos = 1;

local function gBits32()
    local W, X, Y, Z = Byte(ByteString, Pos, Pos + 3);

	W = BitXOR(W, 0)
	X = BitXOR(X, 0)
	Y = BitXOR(Y, 0)
	Z = BitXOR(Z, 0)

    Pos	= Pos + 4;
    return (Z*16777216) + (Y*65536) + (X*256) + W;
end;

local function gBits8()
    local F = BitXOR(Byte(ByteString, Pos, Pos), 0);
    Pos = Pos + 1;
    return F;
end;

local function gBits16()
    local W, X = Byte(ByteString, Pos, Pos + 2);

	W = BitXOR(W, 0)
	X = BitXOR(X, 0)

    Pos	= Pos + 2;
    return (X*256) + W;
end;

local function gFloat()
	local Left = gBits32();
	local Right = gBits32();
	local IsNormal = 1;
	local Mantissa = (gBit(Right, 1, 20) * (2 ^ 32))
					+ Left;
	local Exponent = gBit(Right, 21, 31);
	local Sign = ((-1) ^ gBit(Right, 32));
	if (Exponent == 0) then
		if (Mantissa == 0) then
			return Sign * 0; -- +-0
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
        if (Len == 0) then
            return '';
        end;
    end;

    Str	= Sub(ByteString, Pos, Pos + Len - 1);
    Pos = Pos + Len;

	local FStr = {}
	for Idx = 1, #Str do
		FStr[Idx] = Char(BitXOR(Byte(Sub(Str, Idx, Idx)), 0))
	end

    return Concat(FStr);
end;

local gInt = gBits32;
local function _R(...) return {...}, Select('#', ...) end

local function Deserialize()
    local Instrs = {};
    local Functions = {};
	local Lines = {};
    local Chunk = 
	{
		Instrs,
		Functions,
		nil,
		Lines
	};
	local ConstCount = gBits32()
    local Consts = {}

	for Idx=1, ConstCount do 
		local Type =gBits8();
		local Cons;
	
		if(Type==2) then Cons = (gBits8() ~= 0);
		elseif(Type==1) then Cons = gFloat();
		elseif(Type==0) then Cons = gString();
		end;
		
		Consts[Idx] = Cons;
	end;
for Idx=1,gBits32() do 
									local Descriptor = gBits8();
									if (gBit(Descriptor, 1, 1) == 0) then
										local Type = gBit(Descriptor, 2, 3);
										local Mask = gBit(Descriptor, 4, 6);
										
										local Inst=
										{
											gBits16(),
											gBits16(),
											nil,
											nil
										};
	
										if (Type == 0) then 
											Inst[3] = gBits16(); 
											Inst[4] = gBits16();
										elseif(Type==1) then 
											Inst[3] = gBits32();
										elseif(Type==2) then 
											Inst[3] = gBits32() - (2 ^ 16)
										elseif(Type==3) then 
											Inst[3] = gBits32() - (2 ^ 16)
											Inst[4] = gBits16();
										end;
	
										if (gBit(Mask, 1, 1) == 1) then Inst[2] = Consts[Inst[2]] end
										if (gBit(Mask, 2, 2) == 1) then Inst[3] = Consts[Inst[3]] end
										if (gBit(Mask, 3, 3) == 1) then Inst[4] = Consts[Inst[4]] end
										
										Instrs[Idx] = Inst;
									end
								end;for Idx=1,gBits32() do Functions[Idx-1]=Deserialize();end;Chunk[3] = gBits8();
	return Chunk;end;

local function Wrap(Chunk, Upvalues, Env)
	local Instr  = Chunk[1];
	local Proto  = Chunk[2];
	local Params = Chunk[3];

	return function(...)
		local Instr  = Instr; 
		local Proto  = Proto; 
		local Params = Params;

		local _R = _R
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
			Enum		= Inst[1];if Enum <= 46 then if Enum <= 22 then if Enum <= 10 then if Enum <= 4 then if Enum <= 1 then if Enum > 0 then if(Stk[Inst[2]] < Stk[Inst[4]])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end;else do return end;end; elseif Enum <= 2 then if(Stk[Inst[2]]==Stk[Inst[4]])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end; elseif Enum == 3 then Stk[Inst[2]]=Stk[Inst[3]][Stk[Inst[4]]];else Stk[Inst[2]] = Stk[Inst[3]] % Inst[4];end; elseif Enum <= 7 then if Enum <= 5 then InstrPoint=Inst[3]; elseif Enum > 6 then Env[Inst[3]] = Stk[Inst[2]];else 
local A = Inst[2];
local Index = Stk[A]
local Step = Stk[A + 2];
if (Step > 0) then 
	if (Index > Stk[A+1]) then
		InstrPoint = Inst[3];
	else
		Stk[A+3] = Index;
	end
elseif (Index < Stk[A+1]) then
	InstrPoint = Inst[3];
else
	Stk[A+3] = Index;
end
end; elseif Enum <= 8 then if(Stk[Inst[2]] < Stk[Inst[4]])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end; elseif Enum == 9 then Stk[Inst[2]]=Stk[Inst[3]];else if(Stk[Inst[2]] < Stk[Inst[4]])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end;end; elseif Enum <= 16 then if Enum <= 13 then if Enum <= 11 then Stk[Inst[2]]=Stk[Inst[3]][Stk[Inst[4]]]; elseif Enum > 12 then Stk[Inst[2]]=Env[Inst[3]];else InstrPoint=Inst[3];end; elseif Enum <= 14 then if(Stk[Inst[2]]~=Stk[Inst[4]])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end; elseif Enum == 15 then Stk[Inst[2]]=Stk[Inst[3]][Stk[Inst[4]]];else local A=Inst[2];local T=Stk[A];local O=(Inst[4]-1)*50;for Idx=Inst[3],A+1,-1 do T[O+Idx-A]=Stk[Idx];end;end; elseif Enum <= 19 then if Enum <= 17 then Stk[Inst[2]] = Inst[3]; elseif Enum > 18 then InstrPoint=Inst[3];else local A=Inst[2];local T=Stk[A];local O=(Inst[4]-1)*50;for Idx=Inst[3],A+1,-1 do T[O+Idx-A]=Stk[Idx];end;end; elseif Enum <= 20 then Stk[Inst[2]]=#Stk[Inst[3]]; elseif Enum > 21 then if(Stk[Inst[2]]==Stk[Inst[4]])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end;else if(Stk[Inst[2]] == Inst[4])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end;end; elseif Enum <= 34 then if Enum <= 28 then if Enum <= 25 then if Enum <= 23 then 
local A = Inst[2]
Stk[A](Unpack(Stk, A + 1, Inst[3]))
 elseif Enum == 24 then Stk[Inst[2]] = Inst[3];else local A=Inst[2];local C=Inst[3];local n=(C<8 and C) or (C>=32 and (1*2^(C-32)) or ((C-7)*2));local T={}for i=1,n do T[i]=false end;for i=1,n do T[i]=nil end;Stk[A]=T;end; elseif Enum <= 26 then if (Stk[Inst[2]] <= Stk[Inst[4]]) then InstrPoint=Inst[3]; else InstrPoint=InstrPoint+1; end; elseif Enum > 27 then Stk[Inst[2]] = Inst[3];else Stk[Inst[2]]=Stk[Inst[3]] - Inst[4];end; elseif Enum <= 31 then if Enum <= 29 then if(Stk[Inst[2]] < Stk[Inst[4]])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end; elseif Enum > 30 then if(Stk[Inst[2]]==Stk[Inst[4]])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end;else InstrPoint=Inst[3];end; elseif Enum <= 32 then do return end; elseif Enum == 33 then 
local A = Inst[2];
local Step = Stk[A + 2];
local Index = Stk[A] + Step;
Stk[A] = Index;
if (Step > 0) then 
	if (Index <= Stk[A+1]) then
		InstrPoint = Inst[3];
		Stk[A+3] = Index;
	end
elseif (Index >= Stk[A+1]) then
	InstrPoint = Inst[3];
	Stk[A+3] = Index;
end
else do return end;end; elseif Enum <= 40 then if Enum <= 37 then if Enum <= 35 then if (Stk[Inst[2]] <= Stk[Inst[4]]) then InstrPoint=Inst[3]; else InstrPoint=InstrPoint+1; end; elseif Enum > 36 then Stk[Inst[2]]=Stk[Inst[3]];else InstrPoint=Inst[3];end; elseif Enum <= 38 then Env[Inst[3]] = Stk[Inst[2]]; elseif Enum == 39 then InstrPoint=Inst[3];else InstrPoint=Inst[3];end; elseif Enum <= 43 then if Enum <= 41 then Stk[Inst[2]] = Stk[Inst[3]] + Inst[4]; elseif Enum == 42 then Env[Inst[3]] = Stk[Inst[2]];else Stk[Inst[2]] = Inst[3];end; elseif Enum <= 44 then Stk[Inst[2]] = Inst[3]; elseif Enum > 45 then 
local A = Inst[2];
local Step = Stk[A + 2];
local Index = Stk[A] + Step;
Stk[A] = Index;
if (Step > 0) then 
	if (Index <= Stk[A+1]) then
		InstrPoint = Inst[3];
		Stk[A+3] = Index;
	end
elseif (Index >= Stk[A+1]) then
	InstrPoint = Inst[3];
	Stk[A+3] = Index;
end
else if (Stk[Inst[2]]<Stk[Inst[4]])then InstrPoint=Inst[3]; else InstrPoint=InstrPoint+1; end;end; elseif Enum <= 69 then if Enum <= 57 then if Enum <= 51 then if Enum <= 48 then if Enum > 47 then 
local A = Inst[2]
Stk[A](Unpack(Stk, A + 1, Inst[3]))
else if (Stk[Inst[2]]<Stk[Inst[4]])then InstrPoint=Inst[3]; else InstrPoint=InstrPoint+1; end;end; elseif Enum <= 49 then Stk[Inst[2]]=Stk[Inst[3]]; elseif Enum == 50 then Stk[Inst[2]]=Stk[Inst[3]];else Stk[Inst[2]]=Stk[Inst[3]][Stk[Inst[4]]];end; elseif Enum <= 54 then if Enum <= 52 then Stk = {};for Idx = 0, PCount do if Idx < Params then Stk[Idx] = Args[Idx + 1]; else break end; end; elseif Enum == 53 then Stk[Inst[2]]=Wrap(Proto[Inst[3]],nil,Env);else if(Stk[Inst[2]]~=Stk[Inst[4]])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end;end; elseif Enum <= 55 then local A=Inst[2];local C=Inst[3];local n=(C<8 and C) or (C>=32 and (1*2^(C-32)) or ((C-7)*2));local T={}for i=1,n do T[i]=false end;for i=1,n do T[i]=nil end;Stk[A]=T; elseif Enum == 56 then if(Stk[Inst[2]] == Inst[4])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end;else InstrPoint=Inst[3];end; elseif Enum <= 63 then if Enum <= 60 then if Enum <= 58 then 
local A = Inst[2];
local Step = Stk[A + 2];
local Index = Stk[A] + Step;
Stk[A] = Index;
if (Step > 0) then 
	if (Index <= Stk[A+1]) then
		InstrPoint = Inst[3];
		Stk[A+3] = Index;
	end
elseif (Index >= Stk[A+1]) then
	InstrPoint = Inst[3];
	Stk[A+3] = Index;
end
 elseif Enum > 59 then Stk[Inst[2]] = Stk[Inst[3]] + Inst[4];else InstrPoint=Inst[3];end; elseif Enum <= 61 then 
local A = Inst[2];
local Index = Stk[A]
local Step = Stk[A + 2];
if (Step > 0) then 
	if (Index > Stk[A+1]) then
		InstrPoint = Inst[3];
	else
		Stk[A+3] = Index;
	end
elseif (Index < Stk[A+1]) then
	InstrPoint = Inst[3];
else
	Stk[A+3] = Index;
end
 elseif Enum == 62 then if(Stk[Inst[2]] == Inst[4])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end;else Stk[Inst[2]]=Stk[Inst[3]][Stk[Inst[4]]];end; elseif Enum <= 66 then if Enum <= 64 then if(Stk[Inst[2]] ~= Inst[4]) then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end; elseif Enum > 65 then InstrPoint=Inst[3];else Stk[Inst[2]]=Stk[Inst[3]] - Inst[4];end; elseif Enum <= 67 then Stk[Inst[2]]=#Stk[Inst[3]]; elseif Enum > 68 then Stk[Inst[2]] = Inst[3];else if(Stk[Inst[2]]~=Stk[Inst[4]])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end;end; elseif Enum <= 81 then if Enum <= 75 then if Enum <= 72 then if Enum <= 70 then if(Stk[Inst[2]]<=Stk[Inst[4]])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end; elseif Enum == 71 then Stk[Inst[2]] = Stk[Inst[3]] + Inst[4];else Stk = {};for Idx = 0, PCount do if Idx < Params then Stk[Idx] = Args[Idx + 1]; else break end; end;end; elseif Enum <= 73 then 
local A = Inst[2];
local Index = Stk[A]
local Step = Stk[A + 2];
if (Step > 0) then 
	if (Index > Stk[A+1]) then
		InstrPoint = Inst[3];
	else
		Stk[A+3] = Index;
	end
elseif (Index < Stk[A+1]) then
	InstrPoint = Inst[3];
else
	Stk[A+3] = Index;
end
 elseif Enum == 74 then Stk[Inst[2]]=Wrap(Proto[Inst[3]],nil,Env);else 
local A = Inst[2];
local Step = Stk[A + 2];
local Index = Stk[A] + Step;
Stk[A] = Index;
if (Step > 0) then 
	if (Index <= Stk[A+1]) then
		InstrPoint = Inst[3];
		Stk[A+3] = Index;
	end
elseif (Index >= Stk[A+1]) then
	InstrPoint = Inst[3];
	Stk[A+3] = Index;
end
end; elseif Enum <= 78 then if Enum <= 76 then Stk[Inst[2]]=Stk[Inst[3]][Stk[Inst[4]]]; elseif Enum == 77 then Stk[Inst[2]]=Stk[Inst[3]][Stk[Inst[4]]];else Stk[Inst[2]] = Inst[3];end; elseif Enum <= 79 then Stk[Inst[2]] = Stk[Inst[3]] % Inst[4]; elseif Enum > 80 then if (Stk[Inst[2]] <= Stk[Inst[4]]) then InstrPoint=Inst[3]; else InstrPoint=InstrPoint+1; end;else if(Stk[Inst[2]] ~= Inst[4]) then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end;end; elseif Enum <= 87 then if Enum <= 84 then if Enum <= 82 then if(Stk[Inst[2]] == Inst[4])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end; elseif Enum > 83 then Stk[Inst[2]]=#Stk[Inst[3]];else 
local A = Inst[2];
local Index = Stk[A]
local Step = Stk[A + 2];
if (Step > 0) then 
	if (Index > Stk[A+1]) then
		InstrPoint = Inst[3];
	else
		Stk[A+3] = Index;
	end
elseif (Index < Stk[A+1]) then
	InstrPoint = Inst[3];
else
	Stk[A+3] = Index;
end
end; elseif Enum <= 85 then Stk[Inst[2]] = Stk[Inst[3]] + Inst[4]; elseif Enum > 86 then if(Stk[Inst[2]]<=Stk[Inst[4]])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end;else InstrPoint=Inst[3];end; elseif Enum <= 90 then if Enum <= 88 then Stk[Inst[2]]=Stk[Inst[3]]; elseif Enum == 89 then InstrPoint=Inst[3];else Stk[Inst[2]]=Stk[Inst[3]];end; elseif Enum <= 91 then Stk[Inst[2]]=Stk[Inst[3]]; elseif Enum == 92 then if(Stk[Inst[2]]<=Stk[Inst[4]])then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end;else Stk[Inst[2]]=Env[Inst[3]];end;
			InstrPoint	= InstrPoint + 1;
		end;
    end;
end;	
return Wrap(Deserialize(), {}, GetFEnv())();

--[[ IronBrew:tm: obfuscation; Version 2.7.0 ]]
