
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

local ByteString=inflate('\024\000\000\016\024\000\000\000O\171#\009\024\000\000\128\197E\009\012\000\000\192\1982\185\008\000\000\000\000\000\000\000\002\006\000\000\176\177L\004\000\000\000\000\000 \028\129\004\000\000\168\198,\158I@\001\000\000^\031\153g"\137U\004\000\000\000\000\000\204\028\129\001\000\000\184\200:\021\001\000\000\000\000\000 \141\000\000\000\000\000\000\128C\000\000\000\000\000\128\194\017\024\000\000\128\143\139Z\017\000\000\000\000\000\192p\008\000\000\000\000\000 9\002\005\000\000\176\249\192$\151\138\001\000\000\000\000\000@\000\000\000\004\000\000\128\000\000\000\000\000\000\144\006\000\000\000\022\000\000\000\128\002\004\000\000\000\000P\008\001\004\128\001 \000\000\000\006\007\000\0000\000\004\000\004\004@\000\008\000\000\000\000\006\016\000\004\000\002\000@\002\008\000\000\000\000\000\128\002\004\000\000\000\000\000\128\000\002\000\001\000\000\000\016\001\000@\000\000\000\004\018\000\000\000\016\001\004\000\000\000\000P@\002\004\000\000 \000\008\000\000L\000\000\016\000\000\000\000 @\000\016\000\000\000\192\009\000\000\004\000\000@`\000\000\000\004\000\000\000\000\000\000\000\129\002\000\000\184H`\146\215$\016\000\000\000%\001\000\000\000\000\000 \013\000\000\000d\000\000\000\001\001\008\000\002\000\000\128\224\000\008\000\002\000\000@@\000\012\000\003\000\000\000$\001\003\000\000\000\000\000\154\000\001\000\000\016\000\008\008\128\0010\000\000\000\128\000`\000\016\000\000\000\002\002\144\000\012\000\000\192\160\0070\000\008\128\000\128`\002\028\000\002\000\000\000\008\000\020\128\002\000\000\000@\001\011\000\000\000\000\000\150\128\003\000\000\016\000\n\029\192\001\192\000\004\000\001\192\224\000\000\000\024\128\000\128\128\000\028\000\001\000\000\000\192\000\002\128\000\224\000\024\180\000\006\192\002\016\000\000T\000\003 \000\000\000\000>\192\000 \000\000\000\000\018\192\0000\000\000\000\192\009\000\000\004\000\000\000 \000\000\000\002\003\000\000\176\177L.\000\000\000\144\000\000\000\013\n@\000\000\000\002\000\192\017 \000\008\000\001\000\163\008\000\000\002\000\001\000\128\003\000\000\002\000\000\000`\001\000\128\000\000\000\016\004\001\000\128\128\001\000\000\000\000\000@\144\003\004\000\001\000\000\000\168\001\004\000\000@\000\224$\000\002@\000 \000p\164\000\001\192\000\024\000\004\012\128\001 \000\000\000\140(@\000H\000\012\000@\004`\000\000\000\000\000!\003\024\000\n\000\000\0000\005\024\000\002\128\000@0\001\006\128\003\000\000 d\000\009\128\002\000\000\000\008\128\002\192\000\000\000\000N@\001\016\000\008\000\128\021\224\0000\000\000\000\130\014\160\000,\000\000\000`\0088\000\004\000\001\000\160\002(\000\006\000\000\000(\000\020\128\000\000\000\000\164\000\003\000\000\016\000\016\028\128\001\224\000\000\000\0084@\002\240\000\000\000\128\021\160\000\008\000\000\000\194\014p\000@\000\000\000!\003P\000B\000\000\128\128\000,\000\017\000\000\0000\000\030\128\007\000\000  \000\016\192\002\000\000\000D\128\002\000\002\000\000\000)\192\000\000\000\004\000\132\031`\0008\000\000\000\002\002\144\000\136\000\000@\131\007(\000\004\128\004\128\128\000(\000\017\000\000\000X\000\n\000\005@\000h(\001\005@\001\144\000\016\016\000\005`\004\000\000\000F@\001\160\000\008\000\013\027\160\000(\000\012\128\134\016p\000\008\000\001\000\224\006\024\000\014\128\000\000P\001\012\000\005\000\000@@\000\018\000\008\000\000\000\012\000\005@\001\000\000\016\016\128\003 \002\000\000\008\008\128\0020\002\000\000\000\000`\001X\000\000\000\002\002\240\0000\000\000\000@\003\024\000\030\128\000\128\240\004$\000\007\000\000@@\000\n\000\012\000\000\000\148\000\007\192\000\000\0004(\000\005`\000\128\000\026\020\192\0020\000D\000\013\n\224\001\024\000\024\000\000\007\144\000<\000\001\000\128\005\000\000\002\000\000\000\000',1164,'\000\001\002\004\018\006\003\007$\005\008\009\016 @\n\011\013et2:is\017\022?h0mno\240\012\014\015\024#)/57LT[abclru\020\023\025\028%&*+-.13489<=ACDEFIJKMRSUVWZ_jp\019\021\026\027\029\030\031!"\'(,6;>BGHNOPQXY\\]^`dfgkqvwxyz{|');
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
	
		if(Type==3) then Cons = (gBits8() ~= 0);
		elseif(Type==2) then Cons = gFloat();
		elseif(Type==1) then Cons = gString();
		end;
		
		Consts[Idx] = Cons;
	end;
for Idx=1,gBits32() do Functions[Idx-1]=Deserialize();end;for Idx=1,gBits32() do 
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
								end;Chunk[3] = gBits8();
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
			Enum		= Inst[1];if Enum <= 54 then if Enum <= 26 then if Enum <= 12 then if Enum <= 5 then if Enum <= 2 then if Enum <= 0 then for Idx=Inst[2],Inst[3] do Stk[Idx]=nil;end; elseif Enum == 1 then Stk[Inst[2]]=Stk[Inst[3]];else Stk[Inst[2]]=Upvalues[Inst[3]];end; elseif Enum <= 3 then for Idx=Inst[2],Inst[3] do Stk[Idx]=nil;end; elseif Enum == 4 then for Idx=Inst[2],Inst[3] do Stk[Idx]=nil;end;else Stk[Inst[2]][Inst[3]] = Inst[4];end; elseif Enum <= 8 then if Enum <= 6 then 
local A = Inst[2]
local Results, Limit = _R(Stk[A]())
Top = Limit + A - 1
local Edx = 0;
for Idx = A, Top do 
	Edx = Edx + 1;
	Stk[Idx] = Results[Edx];
end;
 elseif Enum == 7 then InstrPoint=Inst[3];else Upvalues[Inst[3]]=Stk[Inst[2]];end; elseif Enum <= 10 then if Enum > 9 then 
local A = Inst[2]
Stk[A] = Stk[A](Unpack(Stk, A + 1, Inst[3])) 
else 
local A = Inst[2]
Stk[A] = Stk[A](Unpack(Stk, A + 1, Inst[3])) 
end; elseif Enum > 11 then local B=Stk[Inst[4]];if not B then InstrPoint=InstrPoint+1;else Stk[Inst[2]]=B;InstrPoint=Inst[3];end;else 
do return Stk[Inst[2]] end
end; elseif Enum <= 19 then if Enum <= 15 then if Enum <= 13 then Stk[Inst[2]]=Stk[Inst[3]]; elseif Enum > 14 then local B=Stk[Inst[4]];if not B then InstrPoint=InstrPoint+1;else Stk[Inst[2]]=B;InstrPoint=Inst[3];end;else 
local A = Inst[2]
local Results, Limit = _R(Stk[A](Unpack(Stk, A + 1, Inst[3])))
Top = Limit + A - 1
local Edx = 0;
for Idx = A, Top do 
	Edx = Edx + 1;
	Stk[Idx] = Results[Edx];
end;
end; elseif Enum <= 17 then if Enum == 16 then Stk[Inst[2]]=Wrap(Proto[Inst[3]],nil,Env);else Stk[Inst[2]]=Stk[Inst[3]]+Stk[Inst[4]];end; elseif Enum == 18 then Stk[Inst[2]]=Stk[Inst[3]];else for Idx=Inst[2],Inst[3] do Stk[Idx]=nil;end;end; elseif Enum <= 22 then if Enum <= 20 then Stk[Inst[2]]=Wrap(Proto[Inst[3]],nil,Env); elseif Enum > 21 then Stk[Inst[2]] = Inst[3];else local A=Inst[2];Top=A+Varargsz-1;for Idx=A,Top do local VA=Vararg[Idx-A];Stk[Idx]=VA;end;end; elseif Enum <= 24 then if Enum > 23 then 
local A = Inst[2]; 
do return Stk[A], Stk[A + 1] end
else Stk[Inst[2]] = Inst[3];end; elseif Enum == 25 then local A=Inst[2];local C=Inst[3];local n=(C<8 and C) or (C>=32 and (1*2^(C-32)) or ((C-7)*2));local T={}for i=1,n do T[i]=false end;for i=1,n do T[i]=nil end;Stk[A]=T;else Stk[Inst[2]]=Stk[Inst[3]];end; elseif Enum <= 40 then if Enum <= 33 then if Enum <= 29 then if Enum <= 27 then InstrPoint=Inst[3]; elseif Enum == 28 then Stk[Inst[2]]=Stk[Inst[3]][Inst[4]];else local NewProto=Proto[Inst[3]];local NewUvals;local Indexes={};NewUvals=Setmetatable({},{__index=function(_,Key)local Val=Indexes[Key];return Val[1][Val[2]];end,__newindex=function(_,Key,Value)local Val=Indexes[Key] Val[1][Val[2]]=Value;end;});for Idx=1,Inst[4] do InstrPoint=InstrPoint+1;local Mvm=Instr[InstrPoint];if Mvm[1]==77 then Indexes[Idx-1]={Stk,Mvm[3]};else Indexes[Idx-1]={Upvalues,Mvm[3]};end;Lupvals[#Lupvals+1]=Indexes;end;Stk[Inst[2]]=Wrap(NewProto,NewUvals,Env);end; elseif Enum <= 31 then if Enum > 30 then Stk[Inst[2]][Inst[3]] = Inst[4];else if not Stk[Inst[2]] then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end;end; elseif Enum == 32 then Stk[Inst[2]] = Inst[3];else Stk[Inst[2]]=Wrap(Proto[Inst[3]],nil,Env);end; elseif Enum <= 36 then if Enum <= 34 then 
local A = Inst[2]
local Results, Limit = _R(Stk[A](Unpack(Stk, A + 1, Inst[3])))
Top = Limit + A - 1
local Edx = 0;
for Idx = A, Top do 
	Edx = Edx + 1;
	Stk[Idx] = Results[Edx];
end;
 elseif Enum == 35 then Stk[Inst[2]]=#Stk[Inst[3]];else Stk[Inst[2]] = Inst[3];end; elseif Enum <= 38 then if Enum == 37 then 
local A = Inst[2]
Stk[A](Unpack(Stk, A + 1, Inst[3]))
else 
do return Stk[Inst[2]] end
end; elseif Enum == 39 then 
local A = Inst[2]
Stk[A] = Stk[A](Stk[A + 1]) 
else 
local A = Inst[2]
Stk[A] = Stk[A]()
end; elseif Enum <= 47 then if Enum <= 43 then if Enum <= 41 then Stk[Inst[2]]=Env[Inst[3]]; elseif Enum > 42 then Stk[Inst[2]] = Inst[3];else Stk[Inst[2]]=Wrap(Proto[Inst[3]],nil,Env);end; elseif Enum <= 45 then if Enum == 44 then Stk[Inst[2]] = Inst[3];else Stk[Inst[2]] = Inst[3];end; elseif Enum == 46 then local A=Inst[2];local B=Stk[Inst[3]];Stk[A+1]=B;Stk[A]=B[Inst[4]];else do return end;end; elseif Enum <= 50 then if Enum <= 48 then 
local A = Inst[2]
Stk[A](Unpack(Stk, A + 1, Inst[3]))
 elseif Enum > 49 then Stk[Inst[2]]=Stk[Inst[3]][Inst[4]];else 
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
end; elseif Enum <= 52 then if Enum > 51 then Stk[Inst[2]]=Env[Inst[3]];else Stk[Inst[2]]=Stk[Inst[3]];end; elseif Enum > 53 then InstrPoint=Inst[3];else Stk[Inst[2]]=Upvalues[Inst[3]];end; elseif Enum <= 81 then if Enum <= 67 then if Enum <= 60 then if Enum <= 57 then if Enum <= 55 then 
local A = Inst[2]
Stk[A](Unpack(Stk, A + 1, Top))
 elseif Enum == 56 then 
do return Stk[Inst[2]] end
else 
local A = Inst[2]
local Results, Limit = _R(Stk[A]())
Top = Limit + A - 1
local Edx = 0;
for Idx = A, Top do 
	Edx = Edx + 1;
	Stk[Idx] = Results[Edx];
end;
end; elseif Enum <= 58 then local A=Inst[2];local C=Inst[3];local n=(C<8 and C) or (C>=32 and (1*2^(C-32)) or ((C-7)*2));local T={}for i=1,n do T[i]=false end;for i=1,n do T[i]=nil end;Stk[A]=T; elseif Enum == 59 then Stk[Inst[2]][Inst[3]] = Stk[Inst[4]];else Stk[Inst[2]]=Stk[Inst[3]][Inst[4]];end; elseif Enum <= 63 then if Enum <= 61 then 
local A = Inst[2]
Stk[A] = Stk[A](Stk[A + 1]) 
 elseif Enum > 62 then local A=Inst[2];local T=Stk[A];local O=(Inst[4]-1)*50;for Idx=Inst[3],A+1,-1 do T[O+Idx-A]=Stk[Idx];end;else local A=Inst[2];local C=Inst[3];local n=(C<8 and C) or (C>=32 and (1*2^(C-32)) or ((C-7)*2));local T={}for i=1,n do T[i]=false end;for i=1,n do T[i]=nil end;Stk[A]=T;end; elseif Enum <= 65 then if Enum > 64 then do return end;else Stk[Inst[2]]=Env[Inst[3]];end; elseif Enum == 66 then 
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
else Stk[Inst[2]][Inst[3]] = Stk[Inst[4]];end; elseif Enum <= 74 then if Enum <= 70 then if Enum <= 68 then 
local A = Inst[2]
Stk[A] = Stk[A](Unpack(Stk, A + 1, Inst[3])) 
 elseif Enum == 69 then Stk[Inst[2]]=Stk[Inst[3]]+Stk[Inst[4]];else local NewProto=Proto[Inst[3]];local NewUvals;local Indexes={};NewUvals=Setmetatable({},{__index=function(_,Key)local Val=Indexes[Key];return Val[1][Val[2]];end,__newindex=function(_,Key,Value)local Val=Indexes[Key] Val[1][Val[2]]=Value;end;});for Idx=1,Inst[4] do InstrPoint=InstrPoint+1;local Mvm=Instr[InstrPoint];if Mvm[1]==77 then Indexes[Idx-1]={Stk,Mvm[3]};else Indexes[Idx-1]={Upvalues,Mvm[3]};end;Lupvals[#Lupvals+1]=Indexes;end;Stk[Inst[2]]=Wrap(NewProto,NewUvals,Env);end; elseif Enum <= 72 then if Enum > 71 then 
local A = Inst[2]
Stk[A] = Stk[A](Unpack(Stk, A + 1, Top))
else 
do return Stk[Inst[2]] end
end; elseif Enum > 73 then local A=Inst[2];local B=Stk[Inst[3]];Stk[A+1]=B;Stk[A]=B[Inst[4]];else local A=Inst[2];Top=A+Varargsz-1;for Idx=A,Top do local VA=Vararg[Idx-A];Stk[Idx]=VA;end;end; elseif Enum <= 77 then if Enum <= 75 then 
local A = Inst[2]
Stk[A] = Stk[A](Unpack(Stk, A + 1, Top))
 elseif Enum == 76 then Stk[Inst[2]]=Stk[Inst[3]];else Stk[Inst[2]]=Stk[Inst[3]];end; elseif Enum <= 79 then if Enum == 78 then 
local A = Inst[2]
Stk[A](Unpack(Stk, A + 1, Inst[3]))
else Stk[Inst[2]]=Stk[Inst[3]]+Stk[Inst[4]];end; elseif Enum > 80 then Stk[Inst[2]]=Env[Inst[3]];else 
local A = Inst[2]; 
do return Stk[A], Stk[A + 1] end
end; elseif Enum <= 95 then if Enum <= 88 then if Enum <= 84 then if Enum <= 82 then 
local A = Inst[2]
Stk[A] = Stk[A](Unpack(Stk, A + 1, Top))
 elseif Enum == 83 then 
local A = Inst[2]
Stk[A] = Stk[A]()
else Stk[Inst[2]]=Stk[Inst[3]];end; elseif Enum <= 86 then if Enum > 85 then local A=Inst[2];Top=A+Varargsz-1;for Idx=A,Top do local VA=Vararg[Idx-A];Stk[Idx]=VA;end;else Stk[Inst[2]]=Env[Inst[3]];end; elseif Enum == 87 then Stk[Inst[2]][Inst[3]] = Stk[Inst[4]];else 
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
end; elseif Enum <= 91 then if Enum <= 89 then local A=Inst[2];local T=Stk[A];local O=(Inst[4]-1)*50;for Idx=Inst[3],A+1,-1 do T[O+Idx-A]=Stk[Idx];end; elseif Enum == 90 then Stk[Inst[2]][Inst[3]] = Inst[4];else do return end;end; elseif Enum <= 93 then if Enum == 92 then 
local A = Inst[2]
Stk[A](Unpack(Stk, A + 1, Top))
else Stk[Inst[2]]=Stk[Inst[3]]+Stk[Inst[4]];end; elseif Enum > 94 then 
local A = Inst[2]
Stk[A] = Stk[A](Stk[A + 1]) 
else Stk[Inst[2]]=Stk[Inst[3]];end; elseif Enum <= 102 then if Enum <= 98 then if Enum <= 96 then Stk[Inst[2]]=#Stk[Inst[3]]; elseif Enum > 97 then Stk[Inst[2]]=Stk[Inst[3]];else 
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
end; elseif Enum <= 100 then if Enum > 99 then Stk[Inst[2]]=Env[Inst[3]];else Stk[Inst[2]]=Stk[Inst[3]];end; elseif Enum > 101 then local A=Inst[2];local B=Stk[Inst[3]];Stk[A+1]=B;Stk[A]=B[Inst[4]];else Upvalues[Inst[3]]=Stk[Inst[2]];end; elseif Enum <= 105 then if Enum <= 103 then do return end; elseif Enum > 104 then Stk[Inst[2]]=Env[Inst[3]];else do return end;end; elseif Enum <= 107 then if Enum == 106 then do return end;else 
local A = Inst[2]
Stk[A](Unpack(Stk, A + 1, Top))
end; elseif Enum > 108 then if not Stk[Inst[2]] then InstrPoint=InstrPoint+1;else InstrPoint=Inst[3];end;else Stk[Inst[2]]=Upvalues[Inst[3]];end;
			InstrPoint	= InstrPoint + 1;
		end;
    end;
end;	
return Wrap(Deserialize(), {}, GetFEnv())();

--[[ IronBrew:tm: obfuscation; Version 2.7.0 ]]
