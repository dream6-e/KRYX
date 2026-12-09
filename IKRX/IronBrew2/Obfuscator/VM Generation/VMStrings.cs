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
-- 指令区的字节拷成可写表：取指时解出来的那一小段用完立刻改写成新密文，
-- 所以任何时刻内存里都只有「正在执行的那一条」是明文
-- 每字节要过两次异或，纯 Lua 的逐位循环顶不住：先把 0..255 的组合拼成一张表
local XB = {};
for a = 0, 255 do for b = 0, 255 do XB[a * 256 + b] = BitXOR(a, b) end end
-- BB 里存的是「已经剥掉外层 XOR_KEY 的密文」：读的时候不用再异或一次
local BB = {};
for Idx = 1, #ByteString do BB[Idx] = BitXOR(Byte(ByteString, Idx), XOR_KEY) end
local PWB = {};
local PF = 0;
-- 同一条指令一个 tick 里会被取两次（主循环一次、融合体内部一次），第二次直接给上一次的结果
local LC, LD, LI = 0, nil, nil;

local IQ = @IM@;
-- 指令块状态塞进表里：三个数字挤在一个 local 上，别让重命名把它们拆成同名变量
local IST = {0, 1, 0};
for Idx = 1, #PaySeed do IST[1] = (IST[1] * @IS@ + Byte(PaySeed, Idx) * 3 + 1) % IQ end;
if IST[1] == 0 then IST[1] = 1 end;

-- 取一个字节：解密钥、查 XOR 表、推进链式状态。三件事挤在一个函数里 —— 这条路径每条
-- 指令都会走一遍，多一次函数调用就是几百万次
local function Ix8()
	local S = IST[1];
	local V = (XB[BB[Pos] * 256 + (S - S % @I8@) / @I8@ % 256] + (S - S % @I7@) / @I7@ % 256) % 256;
	if PF == 1 then PWB[Pos] = V end
	Pos = Pos + 1;
	local c = IST[3] + 1;
	IST[3] = c;
	IST[1] = (S * @I0@ + V * @I1@ + @I2@ + c * @I3@) % IQ;
	IST[2] = (IST[2] * @I6@ + V) % IQ;
	if c % @I4@ == 0 then IST[1] = (IST[1] * @I5@ + IST[2] + c) % IQ end
	if IST[1] == 0 then IST[1] = 1 end
	if IST[2] == 0 then IST[2] = 1 end
	return V;
end;

local function Ix16() local A, B = Ix8(), Ix8() return A + B * 256 end;
local function Ix32() local A, B, C, D = Ix8(), Ix8(), Ix8(), Ix8() return A + B * 256 + C * 65536 + D * 16777216 end;

-- 每条指令落地后再搅一遍：opcode 号和指令序号都进状态
local function IxT(Q, N)
	IST[1] = (IST[1] * @I9@ + Q * @IA@ + N * @IB@) % IQ;
	IST[2] = (IST[2] + Q) % IQ;
	if IST[1] == 0 then IST[1] = 1 end;
end;

-- 解一条指令。返回 nil = 这条是死的，永远不会被执行到
local function IP(N, K)
	local D = Ix8();
	if (gBit(D, 1, 1) == 1) then return nil end
	local Or = ORD[gBit(D, 4, 6) % 6 + 1];
	local I = {Ix16(), nil, nil, nil};
	I[1] = (I[1] - ((N * STATE_PM + STATE_PA) % 65536)) % 65536;
	local t = gBit(D, 2, 3);
	local u = gBit(D, 4, 4);
	local a, w, q, y, s, z;
	if (t == 0) then
		for a = 1, 3 do w = Ix16() q = w % 2 y = (w - q) / 2 if q > 0 then y = K[y] end I[Or[a]] = y end
	elseif (t < 3) then
		for a = 1, 2 do
			if ((u == 0) == (a == 1)) then s = 2 else s = 3 end
			if (s == 2) then z = Ix16() else z = Ix32() end
			q = z % 2 y = (z - q) / 2
			if q > 0 then y = K[y] end
			if ((t == 2) and (s == 3)) then y = y - 65536 end
			I[s] = y
		end
	else
		for a = 1, 3 do s = Or[a]
			if (s == 3) then z = Ix32() else z = Ix16() end
			q = z % 2 y = (z - q) / 2
			if q > 0 then y = K[y] end
			if (s == 3) then y = y - 65536 end
			I[s] = y
		end
	end
	return I;
end;

-- 取指：解密 -> 用新种子把同一段明文重新加密写回 -> 快照换新。
-- 所以同一条指令每执行一次，流里那截密文就不一样；任何时刻只有这一条是明文。
local function IxF(N, D)
	if N == LC and D == LD then return LI end
	local m = D[N];
	if not m then return nil end
	local o = m[1];
	Pos = o; IST[1] = m[3]; IST[2] = m[4]; IST[3] = m[5];
	PF = 1;
	local I = IP(N, m[6]);
	PF = 0;
	local q = I and I[1] or 0;
	local a = (IST[1] * @I9@ + q * @IA@ + IST[3]) % IQ;
	local b = (IST[2] + q) % IQ;
	local c = 0;
	if a == 0 then a = 1 end
	if b == 0 then b = 1 end
	-- 加密用的起始状态要留下来：下次解密是从这个状态起算，不是从推进后的
	local a0, b0 = a, b
	for i = o, Pos - 1 do
		local V = PWB[i];
		local K1 = math.floor(a / @I7@) % 256;
		local K2 = math.floor(a / @I8@) % 256;
		BB[i] = XB[(((V - K1) % 256) * 256 + K2)];
		c = c + 1;
		a = (a * @I0@ + V * @I1@ + @I2@ + c * @I3@) % IQ;
		b = (b * @I6@ + V) % IQ;
		if c % @I4@ == 0 then a = (a * @I5@ + b + c) % IQ end
		if a == 0 then a = 1 end
		if b == 0 then b = 1 end
	end
	D[N] = {o, Pos - o, a0, b0, 0, m[6]};
	LC = N; LD = D; LI = I;
	return I;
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
	-- 指令表本身是空的：所有条目都挂在 metatable 上，每次下标访问才现场解出来
	local ID = {};
	local Instrs = setmetatable({}, {__index = function(t, k) return IxF(k, ID) end});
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