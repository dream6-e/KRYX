namespace IronBrew2.Obfuscator.VM_Generation
{
	public static class VMStrings
	{
		public static string VMP1 = @"
local ORD = {{2,3,4},{2,4,3},{3,2,4},{3,4,2},{4,2,3},{4,3,2}};
local BitXOR = bit and bit.bxor or function(a,b)
    local p,c=1,0
    while a>0 and b>0 do
        local ra,rb=a%2,b%2
        if ra~=rb then c=c+p end
        a,b,p=(a-ra)/2,(b-rb)/2,p*2
    end
    if a<b then a=b end
    while a>0 do
        local ra=a%2
        if ra>0 then c=c+p end
        a,p=(a-ra)/2,p*2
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

	W = BitXOR(W, XOR_KEY)
	X = BitXOR(X, XOR_KEY)
	Y = BitXOR(Y, XOR_KEY)
	Z = BitXOR(Z, XOR_KEY)

    Pos	= Pos + 4;
    return (Z*16777216) + (Y*65536) + (X*256) + W;
end;

local function gBits8()
    local F = BitXOR(Byte(ByteString, Pos, Pos), XOR_KEY);
    Pos = Pos + 1;
    return F;
end;

local function gBits16()
    local W, X = Byte(ByteString, Pos, Pos + 2);

	W = BitXOR(W, XOR_KEY)
	X = BitXOR(X, XOR_KEY)

    Pos	= Pos + 2;
    return (X*256) + W;
end;

-- 常量池流加密：状态由 water-mark 种子 PaySeed 派生，每读一个常量字节推进一次。
-- 每个字节过两道：先减主密钥字节，再异或副密钥字节；回灌同时吃「明文」和「已读字节数」，
-- 每 @CK_NR@ 个字节再拿明文累加器重新播种 —— 第 n 个字节的密钥取决于前 n-1 个字节解出来的内容。
local CMod = @CK_MOD@;
local CSt = 0;
for Idx = 1, #PaySeed do CSt = (CSt * @CK_SM@ + Byte(PaySeed, Idx)) % CMod end;
if CSt == 0 then CSt = 1 end;
local CAcc = 1;
local CCnt = 0;

local function cKey()
	return math.floor(CSt / @CK_D1@) % 256, math.floor(CSt / @CK_D2@) % 256;
end;

local function cMix(V)
	CCnt = CCnt + 1;
	CSt = (CSt * @CK_MUL@ + V * @CK_MB@ + @CK_CK@ + CCnt * @CK_CP@) % CMod;
	CAcc = (CAcc * @CK_AB@ + V) % CMod;
	if CCnt % @CK_NR@ == 0 then
		CSt = (CSt * @CK_RA@ + CAcc + CCnt) % CMod;
	end;
	if CSt == 0 then CSt = 1 end;
	if CAcc == 0 then CAcc = 1 end;
end;

-- 指令块另外一套流密码：初态由同一个 water-mark 派生但走另一组常数，
-- 每读一个字节推进一次，每条指令读完还要拿 opcode 号和指令序号再搅一下。
local IQ = @IM@;
local IZ = 0;
for Idx = 1, #PaySeed do IZ = (IZ * @IS@ + Byte(PaySeed, Idx) * 3 + 1) % IQ end;
if IZ == 0 then IZ = 1 end;
local IW = 1;
local IV = 0;

local function IxK()
	return math.floor(IZ / @I7@) % 256, math.floor(IZ / @I8@) % 256;
end;

local function IxM(Q)
	IV = IV + 1;
	IZ = (IZ * @I0@ + Q * @I1@ + @I2@ + IV * @I3@) % IQ;
	IW = (IW * @I6@ + Q) % IQ;
	if IV % @I4@ == 0 then IZ = (IZ * @I5@ + IW + IV) % IQ end;
	if IZ == 0 then IZ = 1 end;
	if IW == 0 then IW = 1 end;
end;

local function Ix8()
	local K1, K2 = IxK();
	local C = BitXOR(Byte(ByteString, Pos), XOR_KEY);
	Pos = Pos + 1;
	local V = (BitXOR(C, K2) + K1) % 256;
	IxM(V);
	return V;
end;

local function Ix16() local A, B = Ix8(), Ix8() return A + B * 256 end;
local function Ix32() local A, B, C, D = Ix8(), Ix8(), Ix8(), Ix8() return A + B * 256 + C * 65536 + D * 16777216 end;

-- 每条指令落地后再搅一遍：opcode 号和指令序号都进状态
local function IxT(Q, N)
	IZ = (IZ * @I9@ + Q * @IA@ + N * @IB@) % IQ;
	IW = (IW + Q) % IQ;
	if IZ == 0 then IZ = 1 end;
end;

local function cByte()
	local K1, K2 = cKey();
	local C = BitXOR(Byte(ByteString, Pos), XOR_KEY);
	Pos = Pos + 1;
	local V = (BitXOR(C, K2) + K1) % 256;
	cMix(V);
	return V;
end;

local function cInt32()
	local A = cByte();
	local B = cByte();
	local C = cByte();
	local D = cByte();
	return A + B*256 + C*65536 + D*16777216;
end;

local function gFloat()
	local Left = cInt32();
	local Right = cInt32();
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
    if (not Len) then
        Len = cInt32();
        if (Len == 0) then
            return '';
        end;
    end;

	local FStr = {}
	for Idx = 1, Len do
		FStr[Idx] = Char(cByte())
	end

    return Concat(FStr);
end;

local MT = {};
local DP = 0;
local gInt = gBits32;
local function Rv(...) return {...}, Select('#', ...) end

local function Deserialize()
	DP = DP + 1
    local Instrs = {};
    local Functions = {};
	local Lines = {};
	local JG = {};
    local Chunk = 
	{
		Instrs,
		Functions,
		nil,
		Lines,
		JG
	};
	local ConstCount = gBits32()
    local Consts = {}

	for Idx=1, ConstCount do 
		local Type = cByte();
		local Cons;
	
		if(Type==CONST_BOOL) then Cons = (cByte() ~= 0);
		elseif(Type==CONST_FLOAT) then Cons = gFloat();
		elseif(Type==CONST_STRING) then Cons = gString();
		end;
		
		Consts[Idx] = Cons;
	end;
";
		
		public static string VMP2 = @"
local function Wrap(Chunk, Upvalues, Env)
	local Instr  = Chunk[1];
	local Proto  = Chunk[2];
	local Params = Chunk[3];
	local Jt     = Chunk[5];

	return function(...)
		local Instr  = Instr; 
		local Proto  = Proto; 
		local Params = Params;
		local Jt     = Jt;

		local Rv = Rv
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
MC
		while true do
			Inst		= Instr[InstrPoint];
			Enum		= Inst[OP_ENUM];";

		public static string VMP3 = @"
			InstrPoint	= InstrPoint + 1;
		end;
    end;
end;	
local zC = function(m)
	m = GSub(ToStr(m), '^[^:]*:%d+:%s*', '')
	return (GSub(m, '[\r\n\t]+', ' '))
end;
local zR, zN = Rv(XPCall(function() return Wrap(Deserialize(), {}, HostEnv)() end, zC))
if not zR[1] then Error('PFX: ' .. zR[2], 0) end
return Unpack(zR, 2, zN);
";
		public static string VMP2_LI = @"
local function Wrap(Chunk, Upvalues, Env)
	local Instr = Chunk[1];
	local Proto = Chunk[2];
	local Params = Chunk[3];
	local Jt = Chunk[5];

	return function(...)
		local InstrPoint = 1;
		local Jt = Jt;
		local Top = -1;

		local Args = {...};
		local PCount = Select('#', ...) - 1;

		local function Loop()
			local Instr  = Instr; 
			local Const  = Const; 
			local Proto  = Proto; 
			local Params = Params;

			local Rv = Rv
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
MC
			while true do
				Inst		= Instr[InstrPoint];
				Enum		= Inst[OP_ENUM];";
		
		public static string VMP3_LI = @"
				InstrPoint	= InstrPoint + 1;
			end;
		end;

		A, B = Rv(XPCall(Loop, zC))
		if not A[1] then
			local line = Chunk[7][InstrPoint] or '?'
			Error('PFX:' .. line .. ': ' .. A[2], 0)
		else
			return Unpack(A, 2, B)
		end;
	end;
end;	
return Wrap(Deserialize(), {}, HostEnv)();
";
	}
}