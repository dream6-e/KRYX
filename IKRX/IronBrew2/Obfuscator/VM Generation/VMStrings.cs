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
-- 块种子的根。每个常量块都从「根 * B1 + salt * B2 + 块号 * B3」重新起一条链，
-- 块与块之间不串联 —— 于是读端能直接跳到任意一块，只解被用到的那几块。
-- （整段一条长链的话，第 n 个字节的密钥依赖前 n-1 个字节，惰性解码根本无从谈起）
local CSe0 = CSt;
-- 常量单独一个游标：常量字节在载荷里是一段可跳过的区域，不再和指令流共用一个位置
local CPos = 1;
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

-- 解一条指令。返回 nil = 这条是死的，永远不会被执行到。
-- 常量不在这里查表：带常量标志的字段留着下标，等这个函数第一次跑起来再一起换成真值
local function IP(N)
	local D = Ix8();
	if (gBit(D, 1, 1) == 1) then return nil end
	local Or = ORD[gBit(D, 4, 6) % 6 + 1];
	local I = {Ix16(), nil, nil, nil};
	I[1] = (I[1] - ((N * STATE_PM + STATE_PA) % 65536)) % 65536;
	local t = gBit(D, 2, 3);
	local u = gBit(D, 4, 4);
	local a, s, z;
	if (t == 0) then
		-- 三个字段都是 16 位，原样放着（值是「真值 * 2 + 常量标志」）
		for a = 1, 3 do I[Or[a]] = Ix16() end
	elseif (t < 3) then
		for a = 1, 2 do
			if ((u == 0) == (a == 1)) then s = 2 else s = 3 end
			if (s == 2) then z = Ix16() else z = Ix32() end
			-- AsBx 的有符号偏置写在「乘 2 之后」，所以补的是 2 * 65536
			if ((t == 2) and (s == 3)) then z = z - 131072 end
			I[s] = z
		end
	else
		for a = 1, 3 do s = Or[a]
			if (s == 3) then z = Ix32() else z = Ix16() end
			if (s == 3) then z = z - 131072 end
			I[s] = z
		end
	end
	return I;
end;

local function cByte()
	local K1, K2 = cKey();
	local C = BitXOR(Byte(ByteString, CPos), XOR_KEY);
	CPos = CPos + 1;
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

-- 常量池惰性解码：CD = {常量数, 块大小, 块偏移表, 块体基准位置, 缓存表, salt, 指令数}
-- 要第 Idx 个常量时，先看缓存；没解过就把它所在的那一块整块解出来。
-- 块种子只由 (根, salt, 块号) 决定，所以可以不碰任何别的块直接跳过去。
local function KV(CD, Idx)
	local Cache = CD[5]
	local V = Cache[Idx]
	if V ~= nil then return V end
	local BS = CD[2]
	local b = math.floor((Idx - 1) / BS)
	local Last = b * BS + BS
	if Last > CD[1] then Last = CD[1] end
	CSt = (CSe0 * @CK_B1@ + CD[6] * @CK_B2@ + b * @CK_B3@) % CMod
	if CSt == 0 then CSt = 1 end
	CAcc = 1
	CCnt = 0
	CPos = CD[4] + CD[3][b + 1]
	for Ix = b * BS + 1, Last do
		local Type = cByte()
		local Cons
		if Type == CONST_BOOL then Cons = (cByte() ~= 0)
		elseif Type == CONST_FLOAT then Cons = gFloat()
		elseif Type == CONST_STRING then Cons = gString() end
		Cache[Ix] = Cons
	end
	return Cache[Idx]
end;

-- 指令字段里存的是「常量下标 * 2 + 1」：最低位是标志，偶数表示这儿就是个普通操作数。
-- 一个函数第一次被调用时，把它的整张指令表过一遍，带标志的字段查出真值、写回数组原位，
-- 之后这条指令再执行就只是普通读取 —— 热路径上没有任何常量相关的分支。
local function Warm(Chunk)
	local CD = Chunk[9]
	-- 同一个 proto 可以被 Wrap 出好几个闭包（每执行一次 CLOSURE 就一个），
	-- 而指令表是 proto 共用的：解析只做一次，标记挂在这张表上而不是闭包上
	if CD[8] then return end
	CD[8] = 1
	local N = CD[7] or 0
	local A1, A2, A3 = Chunk[6], Chunk[7], Chunk[8]
	for Idx = 1, N do
		local a = A1[Idx]
		if a then local r = a % 2
			if r == 1 then A1[Idx] = KV(CD, (a - 1) / 2) else A1[Idx] = a / 2 end end
		a = A2[Idx]
		if a then local r = a % 2
			if r == 1 then A2[Idx] = KV(CD, (a - 1) / 2) else A2[Idx] = a / 2 end end
		a = A3[Idx]
		if a then local r = a % 2
			if r == 1 then A3[Idx] = KV(CD, (a - 1) / 2) else A3[Idx] = a / 2 end end
	end
end;

local MT = {};
local DP = 0;

local gInt = gBits32;
local function Rv(...) return {...}, Select('#', ...) end

local function Deserialize()
	DP = DP + 1
	-- 指令按字段拆成 4 个平行数组（15.2 的 n[U]/e[U]/o[U]/E[U] 形状）：
	-- Instrs=opcode，A1/A2/A3=三个操作数字段，同一下标指向同一条指令
	local Instrs = {};
	local A1, A2, A3 = {}, {}, {};
    local Functions = {};
	local Lines = {};
	local JG = {};
    local Chunk = 
	{
		Instrs,
		Functions,
		nil,
		Lines,
		JG,
		A1,
		A2,
		A3
	};
	-- 常量区：这里只读头部，一个常量都不解。块体留在载荷里当密文躺着，
	-- 等哪个函数第一次真的被调用、用到哪一块再解哪一块（见 KV）。
	-- 整段字节数写死在头部，所以不认识内容的读者也能一步跨过去。
	local ConstCount = gBits32()
	local CSalt = gBits32()
	local CBS = gBits8()
	local CBlk = gBits32()
	local CBl = gBits32()
	local COff = {}
	for Idx = 1, CBlk do COff[Idx] = gBits32() end
	local CBase = Pos
	Pos = Pos + CBl
	Chunk[9] = {ConstCount, CBS, COff, CBase, {}, CSalt, 0};
";
		
		public static string VMP2 = @"
local function Wrap(Chunk, Upvalues, Env)
	local Instr  = Chunk[1];
	local Proto  = Chunk[2];
	local Params = Chunk[3];
	local Jt     = Chunk[5];
	local A1     = Chunk[6];
	local A2     = Chunk[7];
	local A3     = Chunk[8];
	local Fld    = {Instr, A1, A2, A3};

	-- 这个函数第一次被调用时，才把它自己那张指令表里的常量下标换成真值。
	-- 没被调用过的函数，常量池里对应的字节一次都不会被解。
	local CD = Chunk[9];
	local Wm = CD[8];

	return function(...)
		if not Wm then Wm = true; Warm(Chunk) end
		local Instr  = Instr; 
		local Proto  = Proto; 
		local Params = Params;
		local Jt     = Jt;
		local A1     = A1;
		local A2     = A2;
		local A3     = A3;
		local Fld    = Fld;
		local IPos   = 1;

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
			IPos		= InstrPoint;
			Enum		= Instr[IPos];";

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
	local A1 = Chunk[6];
	local A2 = Chunk[7];
	local A3 = Chunk[8];
	local Fld = {Instr, A1, A2, A3};

	local CD = Chunk[9];
	local Wm = CD[8];

	return function(...)
		if not Wm then Wm = true; Warm(Chunk) end
		local InstrPoint = 1;
		local Jt = Jt;
		local A1 = A1;
		local A2 = A2;
		local A3 = A3;
		local Fld = Fld;
		local IPos = 1;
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
				IPos		= InstrPoint;
					Enum		= Instr[IPos];";
		
		public static string VMP3_LI = @"
				InstrPoint	= InstrPoint + 1;
			end;
		end;

		A, B = Rv(XPCall(Loop, zC))
		if not A[1] then
			local line = Chunk[4][InstrPoint] or '?'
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