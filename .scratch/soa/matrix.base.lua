-- obfuscated by Prometheus0x5b
local y = newproxy();
return ((({ [y] = function(...)
		local y;
		local function f(f)
			local K;
			local j = BQ.unpack or qN;
			local function z(...)
				return { n = N("#", ...), ... };
			end;
			local function l(j)
				if j == 0x10E59 then
					K = z(y[f - 57415]);
					return nil;
				end;
			end;
			local A = 69209;
			while A do
				A = l(A);
			end;
			if K then
				return j(K, 0x1, K.n);
			end;
		end;
		local K, j;
		local z;
		local l;
		local A;
		local B;
		local p;
		local function r(y)
			local f;
			local K = BQ.unpack or qN;
			local function j(...)
				return { n = N("#", ...), ... };
			end;
			local function z(K)
				if K == 0Xddbf then
					f = j(((y * 1664525 + 0x3C6Ef35f)) % 0X100000000);
					return nil;
				end;
			end;
			local l = 56767;
			while l do
				l = z(l);
			end;
			if f then
				return K(f, 0x1, f.n);
			end;
		end;
		local function C(y, f, K)
			local j;
			local z;
			local l;
			local A = BQ.unpack or qN;
			local function p(...)
				return { n = N("#", ...), ... };
			end;
			local function C(j, z, A)
				if j < 0Xdd6d then
					if j > 298115e-1 then
						if j == 50743 then
							l = p({
									((A[0X1] % 0X40000)) * 0x2 + 1,
									A[2] % 262144,
									A[0x3] % 0x10000,
									((A[4] % 262144)) * 2 + 1,
									A[0x5] % 0X400,
									A[0x6],
									A[0x7],
								});
							return nil, z, A;
						end;
					else
						if j == 0X22b0 then
							z = (((((B * 0x9e3779B1) % 4294967296 + y * 40503) + f * 0x61) + K)) % 0X100000000;
							return 0x13456, z, A;
						end;
					end;
				else
					if j < 707805e-1 then
						if j == 0Xf4a3 then
							for y = 0X1, 7, 0x1 do
								z = r(z);
								A[y] = z;
							end;
							return 50743, z, A;
						end;
					else
						if j == 78934 then
							A = {};
							return 62627, z, A;
						end;
					end;
				end;
			end;
			local E = 0x22B0;
			while E do
				E, j, z = C(E, j, z);
			end;
			if l then
				return A(l, 0x1, l.n);
			end;
		end;
		local function E(y, f)
			local K;
			local j;
			local z;
			local l = BQ.unpack or qN;
			local function A(...)
				return { n = N("#", ...), ... };
			end;
			local function B(K, j, l)
				if K > 466105e-1 then
					if K > 0Xd314 then
						if K < 735355e-1 then
							if K == 0xDb74 then
								if not j then
									z = A();
									return nil, j, l;
								end;
								return 0xa171, j, l;
							end;
						else
							if K == 90891 then
								j = y[0X853ED2];
								return 0XDb74, j, l;
							end;
						end;
					else
						if K == 0XcAB4 then
							if l then
								for y = 0x1, #l, 1 do
									E(l[y], f);
								end;
							end;
							return nil, j, l;
						end;
					end;
				else
					if K > 29568 then
						if K < 0x92FD then
							if K == 33929 then
								f[2] = f[0x2] + j[1];
								return 0x6277, j, l;
							end;
						else
							if K == 0xa171 then
								f[0x1] = f[1] + #y[0X3b7c05];
								return 33929, j, l;
							end;
						end;
					else
						if K == 0x6277 then
							l = y[0XDd51e9];
							return 51892, j, l;
						end;
					end;
				end;
			end;
			local p = 90891;
			while p do
				p, K, j = B(p, K, j);
			end;
			if z then
				return l(z, 0X1, z.n);
			end;
		end;
		local function g(y, z, l)
			local B;
			local r;
			local C;
			local E, I, F, d, m, o;
			local D, V, i, P, k;
			local s;
			local c;
			local S, v;
			local e;
			local a;
			local b = BQ.unpack or qN;
			local function R(...)
				return { n = N("#", ...), ... };
			end;
			local function U(B, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b)
				if B < 511535e-1 then
					if B > 0X6550 then
						if B > 37986 then
							if B < 445745e-1 then
								if B == 0X9773 then
									V, i, P, k, s = l[0x1], l[2], l[0X3], l[0X4], l[5];
									return 0xCaD9, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
								end;
							else
								if B == 0Xc4Ca then
									C = y[3898373];
									return 95590, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
								end;
							end;
						else
							if 345805e-1 > B then
								if B == 31960 then
									a = R(z);
									return nil, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
								end;
							else
								if B == 37201 then
									I, F, d, m, o, D = r[0x3], r[0X4], r[5], r[0X6], r[0X7], r[8];
									return 38771, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
								end;
							end;
						end;
					else
						if B < 86025e-1 then
							if B == 6039 then
								y[0x3B7C05] = v;
								return 0x14e77, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
							end;
						else
							if B > 0x3CB3 then
								if B == 19912 then
									S = ((l[0x7] + z * 0X19919)) % 4294967296;
									return 11166, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
								end;
							else
								if B == 11166 then
									v, e = {}, 1;
									return 0x12CF2, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
								end;
							end;
						end;
					end;
				else
					if B < 813325e-1 then
						if 697995e-1 > B then
							if B < 57698 then
								if B == 51929 then
									c = ((l[0x6] + z * 0X1eeF)) % 0x100000000;
									return 0X4Dc8, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
								end;
							else
								if B == 0Xf7Eb then
									b = y[14504425];
									return 0x17AdF, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
								end;
							end;
						else
							if B > 0x12B2b then
								if B == 0X12cF2 then
									for y = 1, E, 1 do
										local z, l = {}, 0;
										for B = 0x1, #D, 1 do
											local p = D[B];
											local r, E = 0, 0X1;
											for z = 1, p[3], 0X1 do
												l = l + 0X1;
												local B, g = 0x18, 4;
												if z == p[0x3] then
													B, g = p[4], p[5];
												end;
												local I = 0x2 ^ B;
												local F = 0;
												for y = 0x1, g, 0x1 do
													F = F * 0x40 + A[mi[K[j(f(0Xe098), 0x11D945a343df)]](C, e)];
													e = e + 1;
												end;
												local d = ((((c * V + S * i) + y * P) + l * s)) % 0x100000000;
												local m = d % 67108864;
												local o = ((m * m)) % 4294967296;
												c = (((o + S) + y)) % 0x100000000;
												S = (((d + c) + l)) % 0X100000000;
												r = r + ((((F - ((c * k + S)) % I)) % I)) * E;
												E = E * 0X1000000;
											end;
											for y = p[1], p[0x2], 1 do
												local f = I[y];
												local K = r % f;
												r = ((r - K)) / f;
												z[y] = K;
											end;
										end;
										local B = {};
										B[1] = z[1] + 0X1;
										local r, E = z[0X2], z[0x3];
										for y = 0x1, r, 0X1 do
											local f = z[3 + y];
											local K = p[y];
											if E % 0X2 == 0X1 then
												B[K] = m[(f - d[y]) + 0X1];
											else
												B[K] = f + F[y];
											end;
											E = ((E - E % 2)) / 2;
										end;
										local g = o[y];
										if g then
											B[4875535] = g;
										end;
										v[y] = B;
									end;
									return 6039, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
								end;
							else
								if B == 76132 then
									r = y[0x853ED2];
									return 99318, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
								end;
							end;
						end;
					else
						if B > 962905e-1 then
							if B < 981545e-1 then
								if B == 0X17Adf then
									if b then
										for y = 1, #b, 1 do
											z = g(b[y], z + 0x1, l);
										end;
									end;
									return 0X7cd8, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
								end;
							else
								if B == 99318 then
									if not r then
										a = R(z);
										return nil, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
									end;
									return 0XC4cA, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
								end;
							end;
						else
							if B > 906065e-1 then
								if B == 0x17566 then
									E = r[0X1];
									return 0x9151, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
								end;
							else
								if B == 85623 then
									y[0x853ED2] = nil;
									return 63467, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e, b;
								end;
							end;
						end;
					end;
				end;
			end;
			local x = 76132;
			while x do
				x, B, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e = U(x, B, r, C, E, I, F, d, m, o, D, V, i, P, k, s, c, S, v, e);
			end;
			if a then
				return b(a, 0X1, a.n);
			end;
		end;
		local function I(y, f, K)
			local j;
			local z;
			local l;
			local A;
			local B = BQ.unpack or qN;
			local function p(...)
				return { n = N("#", ...), ... };
			end;
			local function r(j, z, l, B)
				if 422725e-1 > j then
					if 320975e-1 > j then
						if j > 160955e-1 then
							if j == 29328 then
								for y = 1, f, 1 do
									z[y] = {};
								end;
								return 2863, z, l, B;
							end;
						else
							if j == 2863 then
								for f = 1, #y, 1 do
									local K = y[f];
									for y = 1, #K, 1 do
										local f = K[y];
										local j = f[3];
										if f[4] then
											j = z[j];
										end;
										z[f[0x1]][f[2]] = j;
									end;
									y[f] = nil;
								end;
								return 0X8833, z, l, B;
							end;
						end;
					else
						if j > 362405e-1 then
							if j == 0x92eE then
								g(l[1], 0x1, C(B[1], B[2], l[2]));
								return 0x10619, z, l, B;
							end;
						else
							if j == 0x8833 then
								l = z[K];
								return 80037, z, l, B;
							end;
						end;
					end;
				else
					if j > 0X11F5f then
						if j > 857425e-1 then
							if j == 0x16538 then
								z = {};
								return 0X7290, z, l, B;
							end;
						else
							if j == 80037 then
								B = { 0, 0 };
								return 0XB753, z, l, B;
							end;
						end;
					else
						if 57014 > j then
							if j == 0xb753 then
								E(l[0X1], B);
								return 0x92EE, z, l, B;
							end;
						else
							if j == 67097 then
								A = p(l);
								return nil, z, l, B;
							end;
						end;
					end;
				end;
			end;
			local I = 0X16538;
			while I do
				I, j, z, l = r(I, j, z, l);
			end;
			if A then
				return B(A, 0X1, A.n);
			end;
		end;
		local F = 1;
		while true do
			if F <= 0x5 then
				if F <= 2 then
					if F <= 1 then
						if F == 1 then
							y = {
									"zj6BoV0%Vh",
									"5zQc0ndei97==",
									"zCHg\"",
									"zsGZPJu3",
									"5PcdNcR5v",
									"5LHy6vl==",
									"z]mmsokd[UVSL?4M<Dc$HZ[u`$2?upW>Q@*$JY!XnjY[@ej!E>N.LITQHCoB$o;g",
									"z1X",
									"5NI5YbvXQ3weKjl==",
									"5ql==",
									"53w4pofo9",
									"5x7==",
									"5W7==",
									"5HTdtdhHXaI2o",
									"zn=",
									"z,\'m8",
									"zWZN+ek-5",
									"z;CLA9",
									"z2l2/[sWE&IuON7pVjZ",
									"z`E@U8,fZ.t=88!RVFsOW2@6(",
									"5U9M=",
									"z\\Q=2g",
									"z^>MZ\'h$uYQM\\U&WCD%o]c<[$ZFFWbi*>1*ZmNH[9+pm0nF%hH?HE\\cARXT98F9CoJh4B:e5RuSq`NgCmscM):LRE?[N25A2L;W697lZ?S_V5.\'!cG3CnHe\"p4:0)fgqEOPe@I\\[k@#Bk&cu,@^06e,d9;.5QOA]-$VH3>$BHQ20gqeZRN&^-=\\@:gNW*)adI24;one6A!htb6G/gT_",
									"zY>EJ?;Tf\\<\'_T#^1?FronJA,h65XgA2ctP>[8IKR;kD/]nE<S<.\'",
									"z+YKV9A(a\"GFU^uP6;;df1?h/]>&j(&43#>lN%JhIp=LS.^q68#tP4C/*4Q$W",
									"z<,?#>eQT",
									"5VPOzK9oocy066kUIEtDuCVb7GS5MxJbGhzT=",
									"5Vzjx3S==",
									"z]?fdR9pH[c$,KdtGDX\'D2.",
									"zL%Vbu",
									"zsMKBjaJR",
									"52k5qs5Gh",
									"za_16/Y\'",
									"5mb4AN7==",
									"zc[eg/3N#O%*,1YpDA",
									"5A8==",
									"z:\"toJZJ2dLWb0B81`kJ0+!D%hch3=qLMbjU2Z^>Wp_Y/6oo(Y71\"3f@DH5P@C9[h7E?\'Vi4-$21YLG+C^)og`H9VL<>ef?]%Up!?JO0XEcYWDYs$&qp$4_t84/];1([Pqrai!M/6UkaUkT#ic_\'3\"MIQE\"g;$H@B;Ck4gu=B+pR-9Zl8!FqKj?a_`!O%P]h5^&.:Q3ZKd?D-edIP(F]ko).8D;B<]3u]?]s1`PMW##j6q0sNjVF1l%C^Vk5H*J\'H!AOe7/.12UDjDZCV;oj6<97$,_K0s&`HI[c=NATLiO4d$fReON>Xbsa9mkihm(d20Mdj)GXk%<\\@7l^*;X!oc-9)(BU)\\,BiDl=8r]po",
									"zZC",
									"5q2/GuTNRO8==",
									"5gS==",
									"5WC/qBv/j62dl",
									"5cmRKu9uhGWtWUH4XPDsiRtJDrbV04/ODVJzKeNHtx4ALnVozmXnx9ZNzw3Wx6uTH7Sak",
									"zVA3A1M=TRW6A8AX_fS=`1X=9DY=\"F2&Y\'UW=%N-h:d:=JKZos,(rqhnG>#4Ak9[YH0nlO][_q8MRuQVj",
									"z>J%j#",
									"z1i1icFYQ<q<D*R:%XpJK/>[#VnuL#Vpe6",
									"5To74ogXH",
									"zmmtg6s\\OQ@D2l75M:DOF\\>_#F+rJ9",
									"5+2XBaSjG",
									"z_sH$%fad",
									"5Wl==",
									"za^D%RpK*Fl",
									"zAA!\"=F8p$R_i,FKN\'l5.*QcP?n*En.hrng26PiT<",
									"5oCybeoLiZ2JWA21=",
									"z-!-5RC[[D",
									"z^+6P-U`NJ",
									"5w+As0POk",
									"zoY",
									"z",
									"545DdDk1dgeFZhKE1GEECRl==",
									"5oCy6A0L4Vl==",
									"5sNbO",
									"5q7whocn=",
									"5B0wLnmMomMM=",
									"5cCiXxK7=",
									"5gd4Te8==",
									"5COLiEVnW4A6dbTPhF7rlNHpVeRg7SvRFReLXYGl=",
									"z+lZ&g",
									"z`oPphRPFm(;)=fNmneZ8d,2^",
									"5e1Sn2V7=",
									"5aoAJIDEZTlE=",
									"z;W1e#*X",
									"5srb6gArw",
									"z*A/\\DdWnbi!a_",
									"z]g+^@ME\'bahcN;g6C,m@E@kkZTW3X&_;*NKNMMh>k_3hkl\\ZUN#F4qsMInJenGI,*hr^(H4LXrgW\'\"]i0\\an$$]\"[d\';t&>0q,U\";[9d6oU(sRV>erDR^\"$\'2HC/^XNS\';*iNS66Zf[)G0*\\;J*IsVeND$@CoISRH`C\\%N/X3_dW[LVh]?U8a..\'Z><]QuV6h5\"#)^jeds7+)S<2\\mc#_2\'*M2lb;\\$CAMuc7e/lm4aM&Wa2Bs1S]d@\"_89$]cQsh3\\jS/9kNUFone(\\egbHt9b^;]bJ].c.WWV_L%pP3b_c=8D/7``L`NZ5F17s5#+8<:AC7+`=J<A`9)*E]P#[U&HLRF\"Ek#)&W41R)7R[(1_@d/WBZhK3btuQu)QY2P8K5!l@ThJXWAh`P:cjXrj;?:b`>md40h-L,^5)MtueeqS/$Jp1G0i.s,I\\k.qld]W\'fPP1ZDUe\"P6pKs,t+lGnM_j0Kb4,@K97LDTfDoo1lWo8=m5d:S0>#f?F1C60d*2PR-3RQ5i-WAKkgB!2S;_khi\'\'1+1\'frdD=7H^iF^CDSe=^VlG+s>#+Q1a%Ip$5D@<mKWcNKf6tMEur/p\\mtgki>I%$/U1FU\\qGHpuiH)gb,1HO7A@H7Y`pAnL\\N%c9=YPB]P\\1a6q<\\.71,C)7pH3<BKiDo8,=\\GdqRMc1FPtnYfl0HVMhJ=\'gP8Wt1l^!CUJ4MQPPa:eCik.70",
									"5PCHhUYT=",
									"5V8==",
									"5luet",
									"zC#28qe_hM9Ytc",
									"5qZKKdpa=",
									"5iS==",
									"5W6A8FG7=",
									"zu&",
									"5FwnB4f2R",
									"55dG1ccu8C8==",
									"zkXXUp2Kp",
									"5nl==",
									"5dmG9jpdMe5Jv5vR4NypIu59A59hn0q/UyjJPNOdoptJtjN7qQzE/MPfF",
									"5gOyXgOJT",
								};
							F = 2;
						end;
					else
						if F == 0x2 then
							for f, K in X({ { 0x1, 0X58 }, { 0X1, 0X25 }, { 38, 88 } }) do
								while K[0X1] < K[2] do
									y[K[1]], y[K[0x2]], K[0x1], K[0X2] = y[K[2]], y[K[0X1]], K[0x1] + 0X1, K[2] - 0X1;
								end;
							end;
							F = 0X3;
						end;
					end;
				else
					if F <= 3 then
						if F == 3 then
							do
								local f = CM;
								local K = u.floor;
								local j = {
										u = 0x7,
										x = 22,
										T = 0x34,
										N = 0X1C,
										A = 0x1B,
										j = 0x3F,
										["5"] = 47,
										["/"] = 0x1,
										U = 42,
										k = 49,
										D = 0x23,
										J = 5,
										c = 0x3c,
										["1"] = 20,
										e = 25,
										F = 19,
										V = 0x1e,
										["2"] = 6,
										a = 0x4,
										y = 61,
										G = 0X15,
										q = 31,
										v = 43,
										Q = 2,
										t = 0X8,
										h = 36,
										["3"] = 0x33,
										R = 0x12,
										f = 0XA,
										g = 24,
										r = 0X3A,
										["8"] = 16,
										I = 15,
										Y = 0X1a,
										P = 57,
										B = 11,
										Z = 29,
										l = 0,
										b = 0x2d,
										d = 39,
										["9"] = 0x37,
										o = 0X17,
										["0"] = 0X26,
										O = 0X36,
										H = 0xe,
										W = 34,
										m = 3,
										L = 0x11,
										["4"] = 0X25,
										i = 33,
										C = 53,
										K = 62,
										S = 0X30,
										p = 50,
										n = 40,
										z = 0X2c,
										w = 0x9,
										["+"] = 0x3B,
										["6"] = 41,
										E = 0X38,
										s = 0xd,
										X = 0X2E,
										["7"] = 0X20,
										M = 12,
									};
								local z = mi.char;
								local l = y;
								local A = BQ.concat;
								local B = mi.sub;
								local p = mi.len;
								local r = BQ.insert;
								local C = {
										["^"] = 2,
										["/"] = 76,
										W = 35,
										H = 66,
										I = 18,
										R = 0x4B,
										["-"] = 0X2A,
										["0"] = 72,
										["."] = 33,
										[","] = 0x45,
										D = 65,
										e = 71,
										S = 15,
										["?"] = 13,
										V = 9,
										E = 57,
										j = 0x2F,
										c = 64,
										M = 0x2e,
										P = 34,
										q = 82,
										["!"] = 40,
										["="] = 0X3c,
										f = 0x38,
										t = 0Xc,
										_ = 0,
										["7"] = 59,
										h = 0X3,
										["\'"] = 0x3F,
										["`"] = 0x1D,
										["5"] = 0X3A,
										B = 39,
										g = 74,
										u = 0x24,
										[">"] = 0x46,
										["3"] = 0X36,
										k = 52,
										[";"] = 24,
										O = 0x13,
										b = 84,
										["\\"] = 31,
										["@"] = 0x3E,
										["6"] = 11,
										["\""] = 83,
										T = 0x32,
										a = 0X6,
										l = 0x1C,
										["1"] = 37,
										Q = 0x50,
										m = 1,
										G = 78,
										K = 0X3D,
										o = 0X49,
										Z = 0X8,
										["*"] = 0X37,
										A = 48,
										["8"] = 41,
										U = 0x35,
										[":"] = 10,
										C = 30,
										["9"] = 21,
										X = 23,
										s = 32,
										["%"] = 67,
										["4"] = 4,
										["<"] = 0X4f,
										["#"] = 17,
										n = 0X10,
										i = 0x14,
										r = 0x2c,
										["]"] = 45,
										["+"] = 0X5,
										F = 14,
										["&"] = 0X51,
										["["] = 0x4d,
										J = 0X7,
										d = 43,
										["2"] = 0X19,
										["("] = 38,
										["$"] = 68,
										Y = 51,
										N = 22,
										p = 0X31,
										L = 27,
										[")"] = 26,
									};
								for y = 0x1, #l, 1 do
									local E = l[y];
									if f(E) == "string" then
										local f = B(E, 1, 1);
										if f == "5" then
											E = B(E, 2);
											local f = p(E);
											local C = {};
											local g = 1;
											local I = 0;
											local F = 0;
											while g <= f do
												local y = B(E, g, g);
												local l = j[y];
												if l then
													I = I + l * (64 ^ ((3 - F)));
													F = F + 0x1;
													if F == 4 then
														F = 0;
														local y = K(I / 0X10000);
														local f = K((I % 0X10000) / 256);
														local j = I % 256;
														r(C, z(y, f, j));
														I = 0;
													end;
												elseif y == "=" then
													r(C, z(K(I / 0X10000)));
													if g >= f or B(E, g + 1, g + 1) ~= "=" then
														r(C, z(K((I % 65536) / 0X100)));
													end;
													break;
												end;
												g = g + 0x1;
											end;
											l[y] = A(C);
										elseif f == "z" then
											E = B(E, 2);
											local f = p(E);
											local j = {};
											local g = 1;
											while g <= f do
												local y = (f - g) + 1;
												local l = y >= 0x5 and 0x5 or y;
												local A = 0;
												local p = l > 0X1;
												for y = 0, 4, 0x1 do
													local f;
													if y < l then
														local K = B(E, g + y, g + y);
														f = C[K];
														if not f then
															p = false;
															break;
														end;
													else
														f = 0x54;
													end;
													A = A * 85 + f;
												end;
												if p then
													local y = K(A / 16777216) % 0X100;
													local f = K(A / 0x10000) % 0x100;
													local B = K(A / 256) % 0x100;
													local p = A % 0x100;
													if l == 5 then
														r(j, z(y, f, B, p));
													elseif l == 0x4 then
														r(j, z(y, f, B));
													elseif l == 0x3 then
														r(j, z(y, f));
													elseif l == 2 then
														r(j, z(y));
													end;
												end;
												g = g + l;
											end;
											l[y] = A(j);
										end;
									end;
								end;
							end;
							F = 4;
						end;
					else
						if F <= 4 then
							if F == 0X4 then
								do
									local y = 2;
									local z = mi[f(57474)];
									local l = 0;
									local A = W({}, { [f(57424)] = function(y, K)
												local j;
												local z;
												local l = BQ.unpack or qN;
												local function A(...)
													return { n = N("#", ...), ... };
												end;
												local function B(j, l)
													if 17461 > j then
														if j == 4360 then
															y[K] = l;
															return 30562, l;
														end;
													else
														if 54105 > j then
															if j == 0x7762 then
																z = A(l);
																return nil, l;
															end;
														else
															if j == 0X12f50 then
																l = mi[f(0xe082)](K - 1);
																return 4360, l;
															end;
														end;
													end;
												end;
												local p = 0X12F50;
												while p do
													p, j = B(p, j);
												end;
												if z then
													return l(z, 0x1, z.n);
												end;
											end });
									local B = u[f(57456)];
									local p = {};
									local function r()
										local f;
										local K;
										local j;
										local z = BQ.unpack or qN;
										local function A(...)
											return { n = N("#", ...), ... };
										end;
										local function r(f, K, z)
											if f > 411335e-1 then
												if f < 59480 then
													if f == 58853 then
														p[K] = nil;
														return 93266, K, z;
													end;
												else
													if 766865e-1 > f then
														if f == 60107 then
															K = #p;
															return 0x5B76, K, z;
														end;
													else
														if f == 93266 then
															j = A(z);
															return nil, K, z;
														end;
													end;
												end;
											else
												if f > 181665e-1 then
													if f == 0X5B76 then
														z = p[K];
														return 0xe5E5, K, z;
													end;
												else
													if f == 0x3277 then
														if #p == 0 then
															l = ((l * 0X41 + 0X8c7a7911481)) % 35184372088832;
															repeat
																y = (y * 101) % 0x101;
															until y ~= 1;
															local f = y % 32;
															local K = 13 - ((y - f)) / 0X20;
															local j = (B(l / 0x2 ^ K) % 0x100000000) / 2 ^ f;
															local z = B((j % 1) * 0x100000000) + B(j);
															local A = z % 65536;
															local r = ((z - A)) / 65536;
															p = {
																	A % 256,
																	((A - A % 0x100)) / 256,
																	r % 256,
																	((r - r % 0x100)) / 256,
																};
														end;
														return 0xEAcB, K, z;
													end;
												end;
											end;
										end;
										local C = 12919;
										while C do
											C, f, K = r(C, f, K);
										end;
										if j then
											return z(j, 1, j.n);
										end;
									end;
									local C = {};
									K = W({}, { [f(57424)] = C, [f(57417)] = nil });
									function j(K, j)
										local z;
										local B;
										local E = BQ.unpack or qN;
										local function g(...)
											return { n = N("#", ...), ... };
										end;
										local function I(z, E)
											if z < 39454 then
												if z == 20218 then
													if (E[j]) then
														B = g(j);
														return nil, E;
													else
														p = {};
														local z = A;
														l = j % 35184372088832;
														y = j % 0Xff + 2;
														local B = #K;
														local C = {};
														local g = 0x5D;
														local I = mi[f(0XE055)];
														for y = 1, B, 0x1 do
															g = (((I(K, y) + r()) + g)) % 0x100;
															C[y] = z[g + 0X1];
														end;
														E[j] = BQ[f(0XE06c)](C);
													end;
													return 0XE542, E;
												end;
											else
												if z > 675445e-1 then
													if z == 0x12a6F then
														E = C;
														return 20218, E;
													end;
												else
													if z == 58690 then
														B = g(j);
														return nil, E;
													end;
												end;
											end;
										end;
										local F = 76399;
										while F do
											F, z = I(F, z);
										end;
										if B then
											return E(B, 0x1, B.n);
										end;
									end;
								end;
								F = 0x5;
							end;
						else
							if F == 0X5 then
								z = {
										K[j(f(57449), 30872071123830)],
										K[j(f(0xe088), 0x9a023a5f70a)],
										K[j(f(57418), 27107174798044)],
										K[j(f(0xe09a), 0x1E9CeA8De35b)],
										K[j(f(57486), 1327335790062)],
										K[j(f(0xE07a), 0x1ED62466c581)],
										K[j(f(57488), 0x40e0d9Ff73a)],
										K[j(f(57420), 18100185436026)],
										K[j(f(57502), 0x121Ef5c5b59C)],
										K[j(f(0Xe06A), 0X153f55E59C58)],
										K[j(f(0xe08a), 0X1A6a87aEA7d0)],
										K[j(f(57465), 0X1a8Ba78fE157)],
										K[j(f(0xe075), 34871874653805)],
										K[j(f(57470), 0xC961aBb04f4)],
										K[j(f(0Xe07d), 0xdc9eEF45dde)],
										K[j(f(57493), 0x1FEb2C196097)],
										K[j(f(57422), 0X5504aa72a31)],
										K[j(f(57446), 3679509229185)],
										K[j(f(0XE092), 0X1f1f1Fa73c00)],
										K[j(f(57455), 0X1e5C4340DEd7)],
										K[j(f(0Xe07C), 0Xb73F89B4b95)],
										K[j(f(0XE080), 0xcA222F4A33c)],
										K[j(f(0XE05a), 13820142303433)],
										K[j(f(57430), 0xAfa0c704Cfb)],
										K[j(f(0Xe085), 0x6F8265f6FdB)],
										K[j(f(0XE08b), 29377804345989)],
										K[j(f(0XE08F), 0X1071C2B846e9)],
										K[j(f(57494), 0xeb9B553A87)],
										K[j(f(0xE060), 31530972369840)],
										K[j(f(0xE081), 32953652382471)],
										K[j(f(0XE058), 0X6bA592a17D7)],
										K[j(f(57481), 0Xf6E3a6c2395)],
										K[j(f(57458), 0x924a02AD4f3)],
										K[j(f(57485), 0X1BAdd56Ed2B7)],
										K[j(f(57471), 0X14487d9f15F2)],
										K[j(f(0xe04F), 4023868990439)],
										K[j(f(0XE05C), 20363124134053)],
										K[j(f(0XE074), 0xa5205b141cB)],
										K[j(f(57467), 11176249058535)],
										K[j(f(57492), 31565432872068)],
										K[j(f(57499), 7584815436694)],
										K[j(f(57425), 27360907839075)],
										K[j(f(0Xe062), 0XDdB706ca3Ec)],
										K[j(f(0xe067), 20208630136008)],
										K[j(f(0XE064), 7642761503382)],
										K[j(f(57491), 0x1897bfD802Eb)],
										K[j(f(57453), 26868265041696)],
										K[j(f(57437), 0x9f9978db660)],
										K[j(f(0xe057), 23989982796773)],
										K[j(f(0Xe05f), 32556852477380)],
										K[j(f(57454), 30090806688659)],
										K[j(f(0xe04b), 0x117215Ae813e)],
										K[j(f(0Xe054), 242746360382)],
										K[j(f(0Xe09C), 0XD8ca08Ca68b)],
										K[j(f(57445), 34820442825023)],
										K[j(f(57484), 10015737091382)],
										K[j(f(57459), 0X1F7e66C88BCC)],
										K[j(f(0xe078), 0X1345964C2924)],
										K[j(f(57451), 31266730705562)],
										K[j(f(0XE084), 15940673928511)],
										K[j(f(57426), 29991768561430)],
										K[j(f(0xE068), 0X7a5e283B71a)],
										K[j(f(0XE087), 0XbB9d436BA19)],
										K[j(f(0XE09D), 0X4F0e0055734)],
										K[j(f(0xE099), 0xFFD4A223A19)],
										K[j(f(0XE053), 0X133bAA62a3A4)],
										K[j(f(57416), 31538354824087)],
										K[j(f(57435), 0X9a628f50A6B)],
									};
								F = 0X6;
							end;
						end;
					end;
				end;
			else
				if F <= 0x8 then
					if F <= 0x6 then
						if F == 6 then
							l = K[j(f(0xE097), 0x1e828643730A)];
							F = 0x7;
						end;
					else
						if F <= 7 then
							if F == 7 then
								A = {};
								F = 8;
							end;
						else
							if F == 8 then
								B = 0;
								F = 0X9;
							end;
						end;
					end;
				else
					if F <= 9 then
						if F == 0X9 then
							for y = 0X1, 64, 0x1 do
								local f = l:byte(y);
								A[f] = y - 0x1;
								B = B + f;
							end;
							F = 0XA;
						end;
					else
						if F <= 0XA then
							if F == 0Xa then
								p = {
										0x5,
										2,
										0X3,
										0x4,
									};
								F = 0XB;
							end;
						else
							if F == 11 then
								return ((function(y, f, K, j, l, A, B, p, r, C, E, g, ...)
									local I;
									local F, d, m, o, D, V, i, P, k, s, c, S, v, e, a, b, R, U, x, n, t, XX, Xy, Xf, Xq, XK, Xj, Xz, XT, Xl, XJ, XA, XB, Xp, Xr, XH, XC, XL, XE, Xg, XI, XQ, XY, XF, Xd, XG, XZ, Xm, XO, Xo, Xh, XD, XV, Xi, XP, XM, Xu, Xk, Xs, Xc, XS, Xv, XN, Xe, Xa, Xw, Xb, XW;
									local XR, XU;
									local Xx;
									local Xn;
									local Xt, yX;
									local yy, yf;
									local yq, yK;
									local yj;
									local yz;
									local yT;
									local yl;
									local yJ;
									local yA;
									local yB;
									local yp;
									local yr;
									local function yH(...)
										local y;
										local f = BQ.unpack or qN;
										local function K(...)
											return { n = N("#", ...), ... };
										end;
										local function j(f, ...)
											if f == 27732 then
												y = K({ [-15125997] = yy(i, ...), ... });
												return nil, ...;
											end;
										end;
										local z = 27732;
										while z do
											z = j(z, ...);
										end;
										if y then
											return f(y, 1, y.n);
										end;
									end;
									local yC;
									local yL;
									local yE;
									local yg;
									local yI;
									local yQ;
									local yY;
									local yF;
									local function yd(y)
										local function f(f)
											if f == 61757 then
												yX(XX .. yz(y), 0);
												return nil;
											end;
										end;
										local K = 61757;
										while K do
											K = f(K);
										end;
									end;
									local function yG()
										local y;
										local f;
										local K;
										local j = BQ.unpack or qN;
										local function z(...)
											return { n = N("#", ...), ... };
										end;
										local function l(y, f, j)
											if y < 50676 then
												if y > 39505 then
													if y == 47737 then
														f = yA and yA();
														return 53615, f, j;
													end;
												else
													if y == 31273 then
														j = yI[f];
														return 61795, f, j;
													end;
												end;
											else
												if y < 57705 then
													if y == 53615 then
														if not f then
															K = z(yg);
															return nil, f, j;
														end;
														return 31273, f, j;
													end;
												else
													if y > 72783.5 then
														if y == 83772 then
															K = z(j);
															return nil, f, j;
														end;
													else
														if y == 61795 then
															if not j then
																j = { [s] = 0, [c] = 0 };
																yI[f] = j;
															end;
															return 83772, f, j;
														end;
													end;
												end;
											end;
										end;
										local A = 47737;
										while A do
											A, y, f = l(A, y, f);
										end;
										if K then
											return j(K, 1, K.n);
										end;
									end;
									local function yZ(y, f)
										local K;
										local j;
										local z = BQ.unpack or qN;
										local function l(...)
											return { n = N("#", ...), ... };
										end;
										local function A(K, z)
											if K > 69716 then
												if 89039.5 > K then
													if K == 80541 then
														j = l(y[z]);
														return nil, z;
													end;
												else
													if K == 97538 then
														if z < 1 then
															j = l(nil);
															return nil, z;
														end;
														return 80541, z;
													end;
												end;
											else
												if 56320 > K then
													if K == 53749 then
														z = (y[s] - f) + 1;
														return 97538, z;
													end;
												else
													if K == 58891 then
														if f == 0 then
															j = l(nil);
															return nil, z;
														end;
														return 53749, z;
													end;
												end;
											end;
										end;
										local B = 58891;
										while B do
											B, K = A(B, K);
										end;
										if j then
											return z(j, 1, j.n);
										end;
									end;
									local function ym(y, f)
										local K;
										local j;
										local z = BQ.unpack or qN;
										local function l(...)
											return { n = N("#", ...), ... };
										end;
										local function A(K, z)
											if K > 58861 then
												if K < 78235.5 then
													if K == 61746 then
														if XR then
															j = l(XR(f + 1));
															return nil, z;
														end;
														return nil, z;
													end;
												else
													if K == 94725 then
														if f == 0 then
															j = l(yQ);
															return nil, z;
														end;
														return 55976, z;
													end;
												end;
											else
												if K < 29329.5 then
													if K == 2683 then
														if z then
															if not z[1] and (XR and z[2]) then
																z[1] = XR(z[2]);
															end;
															j = l(z[1]);
															return nil, z;
														end;
														return 61746, z;
													end;
												else
													if K == 55976 then
														z = yZ(y, f);
														return 2683, z;
													end;
												end;
											end;
										end;
										local B = 94725;
										while B do
											B, K = A(B, K);
										end;
										if j then
											return z(j, 1, j.n);
										end;
									end;
									local function yO(y, f, ...)
										local K;
										local function j(j, z)
											local l;
											local A;
											local B = BQ.unpack or qN;
											local function p(...)
												return { n = N("#", ...), ... };
											end;
											local function r(l, B)
												if 49797.5 > l then
													if l == 48155 then
														A = p(B);
														return nil, B;
													end;
												else
													if l < 57442 then
														if l == 51440 then
															B = f(j, z);
															return 63444, B;
														end;
													else
														if l == 63444 then
															if #y ~= K then
																yX(Xf, 2);
															end;
															return 48155, B;
														end;
													end;
												end;
											end;
											local C = 51440;
											while C do
												C, l = r(C, l);
											end;
											if A then
												return B(A, 1, A.n);
											end;
										end;
										local z;
										local l = BQ.unpack or qN;
										local function A(...)
											return { n = N("#", ...), ... };
										end;
										local function B(l, ...)
											if l < 33870.5 then
												if 13103.5 > l then
													if l == 5628 then
														if f == nil then
															z = A(yT(y, ...));
															return nil, ...;
														end;
														return 20579, ...;
													end;
												else
													if l == 20579 then
														if CM(f) ~= Xy then
															z = A(yT(y, f, ...));
															return nil, ...;
														end;
														return 47162, ...;
													end;
												end;
											else
												if 47339 > l then
													if l == 47162 then
														K = #y;
														return 47516, ...;
													end;
												else
													if l == 47516 then
														z = A(yT(y, j, ...));
														return nil, ...;
													end;
												end;
											end;
										end;
										local p = 5628;
										while p do
											p = B(p, ...);
										end;
										if z then
											return l(z, 1, z.n);
										end;
									end;
									local function yo(y)
										local f;
										local K;
										local j;
										local z;
										local l;
										local A = BQ.unpack or qN;
										local function B(...)
											return { n = N("#", ...), ... };
										end;
										local function p(f, K, j, z, A)
											if f > 69006.5 then
												if 82797.5 > f then
													if f > 71541 then
														if f == 73015 then
															if A == 0 and (K[s] > 0 and j > K[s]) then
																l = B(yX(Xq, 2));
																return nil, K, j, z, A;
															end;
															return 70067, K, j, z, A;
														end;
													else
														if f == 70067 then
															if A > 0 then
																if j <= A then
																	l = B(XR(j + 1));
																	return nil, K, j, z, A;
																end;
																local y = yZ(K, j - A);
																if y then
																	if not y[1] and (XR and y[2]) then
																		y[1] = XR(y[2]);
																	end;
																	l = B(y[1]);
																	return nil, K, j, z, A;
																end;
																l = B(XR(j + 1));
																return nil, K, j, z, A;
															end;
															return 94026, K, j, z, A;
														end;
													end;
												else
													if 93303 > f then
														if f == 92580 then
															A = z and z[5] or 0;
															return 73015, K, j, z, A;
														end;
													else
														if f == 94026 then
															l = B(ym(K, j));
															return nil, K, j, z, A;
														end;
													end;
												end;
											else
												if 51470 > f then
													if f < 40610 then
														if f == 33311 then
															if CM(y) == Xy then
																if XR then
																	l = B(XR(y));
																	return nil, K, j, z, A;
																end;
																l = B(nil);
																return nil, K, j, z, A;
															end;
															return 47909, K, j, z, A;
														end;
													else
														if f == 47909 then
															K = yG();
															return 67946, K, j, z, A;
														end;
													end;
												else
													if f < 61488.5 then
														if f == 55031 then
															z = yZ(K, 1);
															return 92580, K, j, z, A;
														end;
													else
														if f == 67946 then
															j = Xt(y) or 1;
															return 55031, K, j, z, A;
														end;
													end;
												end;
											end;
										end;
										local r = 33311;
										while r do
											r, f, K, j, z = p(r, f, K, j, z);
										end;
										if l then
											return A(l, 1, l.n);
										end;
									end;
									local function yh(y, f)
										local K;
										local j;
										local z = BQ.unpack or qN;
										local function l(...)
											return { n = N("#", ...), ... };
										end;
										local function A(K, z)
											if 32310 > K then
												if K < 10580 then
													if K == 2903 then
														if XU then
															XU(y, f);
														end;
														return 29161, z;
													end;
												else
													if 23709 > K then
														if K == 18257 then
															if yL[y] then
																yX(Xz, 2);
															end;
															return 2903, z;
														end;
													else
														if K == 29161 then
															for K = 1, z[s], 1 do
																if z[K][2] == y then
																	z[K][1] = f;
																end;
															end;
															return 35459, z;
														end;
													end;
												end;
											else
												if 35499.5 > K then
													if K == 35459 then
														j = l(y);
														return nil, z;
													end;
												else
													if 54467 > K then
														if K == 35540 then
															z = yG();
															return 73394, z;
														end;
													else
														if K == 73394 then
															if CM(y) == XK then
																local K = yZ(z, 1);
																local A = K and K[5] or 0;
																if A > 0 then
																	if y <= A then
																		j = l(XU(y + 1, f));
																		return nil, z;
																	end;
																	y = y - A;
																end;
																if y == 0 then
																	yQ = f;
																	j = l();
																	return nil, z;
																end;
																local B = yZ(z, y);
																if B then
																	B[1] = f;
																	if XU and B[2] then
																		XU(B[2], f);
																	end;
																	j = l(B[2]);
																	return nil, z;
																end;
																if XU then
																	j = l(XU(y + 1, f));
																	return nil, z;
																end;
																yX(Xj, 2);
															end;
															return 18257, z;
														end;
													end;
												end;
											end;
										end;
										local B = 35540;
										while B do
											B, K = A(B, K);
										end;
										if j then
											return z(j, 1, j.n);
										end;
									end;
									local function yD(y, f)
										local K, j;
										local z;
										local l = BQ.unpack or qN;
										local function A(...)
											return { n = N("#", ...), ... };
										end;
										local function B(K, j, l)
											if K < 64092 then
												if K == 54538 then
													j, l = yJ(y, f);
													return 73646, j, l;
												end;
											else
												if K > 80180 then
													if K == 86714 then
														z = A(j, l);
														return nil, j, l;
													end;
												else
													if K == 73646 then
														if j and XU then
															XU(j, yQ);
														end;
														return 86714, j, l;
													end;
												end;
											end;
										end;
										local p = 54538;
										while p do
											p, K, j = B(p, K, j);
										end;
										if z then
											return l(z, 1, z.n);
										end;
									end;
									local function yV(y, f)
										local K;
										local j;
										local z;
										local l;
										local A;
										local B;
										local p = BQ.unpack or qN;
										local function r(...)
											return { n = N("#", ...), ... };
										end;
										local function C(K, j, z, l, A, p)
											if K < 41183 then
												if 16819.5 > K then
													if K < 12888.5 then
														if K == 9097 then
															if CM(y) ~= a then
																B = r(yX(y, f));
																return nil, j, z, l, A, p;
															end;
															return 66389, j, z, l, A, p;
														end;
													else
														if K == 16680 then
															if A == 0 then
																B = r(yX(y, 0));
																return nil, j, z, l, A, p;
															end;
															return 45783, j, z, l, A, p;
														end;
													end;
												else
													if K < 23054.5 then
														if K == 16959 then
															z = yZ(j, 1);
															return 29150, j, z, l, A, p;
														end;
													else
														if K > 32866.5 then
															if K == 36583 then
																if p then
																	local f = p[4] or (p[3] and p[3][9653459]) or 0;
																	B = r(yX(((yY or XT)) .. (U .. (f .. (Xl .. y))), 0));
																	return nil, j, z, l, A, p;
																end;
																return 88199, j, z, l, A, p;
															end;
														else
															if K == 29150 then
																l = z and z[5] or 0;
																return 61350, j, z, l, A, p;
															end;
														end;
													end;
												end;
											else
												if K > 63869.5 then
													if K < 77294 then
														if K == 66389 then
															j = yG();
															return 16959, j, z, l, A, p;
														end;
													else
														if K < 89987 then
															if K == 88199 then
																B = r(yX(y, A));
																return nil, j, z, l, A, p;
															end;
														else
															if K == 91775 then
																p = yZ(j, A);
																return 36583, j, z, l, A, p;
															end;
														end;
													end;
												else
													if K < 53566.5 then
														if K == 45783 then
															if l > 0 then
																B = r(yX(y, A));
																return nil, j, z, l, A, p;
															end;
															return 91775, j, z, l, A, p;
														end;
													else
														if K == 61350 then
															A = Xt(f) or 1;
															return 16680, j, z, l, A, p;
														end;
													end;
												end;
											end;
										end;
										local E = 9097;
										while E do
											E, K, j, z, l, A = C(E, K, j, z, l, A);
										end;
										if B then
											return p(B, 1, B.n);
										end;
									end;
									local function yi(...)
										local y;
										local f;
										local K;
										local j;
										local z;
										local l;
										local A;
										local B = BQ.unpack or qN;
										local function p(...)
											return { n = N("#", ...), ... };
										end;
										local function r(y, f, K, j, z, l, B, ...)
											if y > 64387.5 then
												if y > 80384 then
													if 89413.5 > y then
														if y == 86992 then
															if K then
																A = p(...);
																return nil, f, K, j, z, l, B, ...;
															end;
															return 91835, f, K, j, z, l, B, ...;
														end;
													else
														if 93897 > y then
															if y == 91835 then
																j = yG();
																return 52024, f, K, j, z, l, B, ...;
															end;
														else
															if y == 95959 then
																if f == 0 then
																	A = p(yX(XJ, 2));
																	return nil, f, K, j, z, l, B, ...;
																end;
																return 73776, f, K, j, z, l, B, ...;
															end;
														end;
													end;
												else
													if y > 72303.5 then
														if y == 73776 then
															K = ...;
															return 86992, f, K, j, z, l, B, ...;
														end;
													else
														if y == 70831 then
															B = f > 1 and yy(2, ...) or XA;
															return 37625, f, K, j, z, l, B, ...;
														end;
													end;
												end;
											else
												if y > 29266.5 then
													if y < 44824.5 then
														if y == 37625 then
															if CM(B) == a then
																A = p(yX(((yY or XT)) .. (U .. (l .. (Xl .. B))), 0));
																return nil, f, K, j, z, l, B, ...;
															end;
															return 15105, f, K, j, z, l, B, ...;
														end;
													else
														if y < 54984 then
															if y == 52024 then
																z = yZ(j, 1);
																return 20908, f, K, j, z, l, B, ...;
															end;
														else
															if y == 57944 then
																f = yy(i, ...);
																return 95959, f, K, j, z, l, B, ...;
															end;
														end;
													end;
												else
													if y > 18006.5 then
														if y == 20908 then
															l = z and z[4] or 0;
															return 70831, f, K, j, z, l, B, ...;
														end;
													else
														if y == 15105 then
															A = p(yX(B, 0));
															return nil, f, K, j, z, l, B, ...;
														end;
													end;
												end;
											end;
										end;
										local C = 57944;
										while C do
											C, y, f, K, j, z, l = r(C, y, f, K, j, z, l, ...);
										end;
										if A then
											return B(A, 1, A.n);
										end;
									end;
									local function yP(y, ...)
										local f;
										local K;
										local j;
										local z;
										local l;
										local A = BQ.unpack or qN;
										local function B(...)
											return { n = N("#", ...), ... };
										end;
										local function p(f, K, j, z, A, ...)
											if f > 50953.5 then
												if f > 69812 then
													if f < 84990 then
														if f == 82470 then
															z = K[c];
															return 87510, K, j, z, A, ...;
														end;
													else
														if f == 87510 then
															A = yH(yq(y, ...));
															return 44753, K, j, z, A, ...;
														end;
													end;
												else
													if f == 57154 then
														l = B(Xx(A, 1, A[-15125997]));
														return nil, K, j, z, A, ...;
													end;
												end;
											else
												if f > 19098.5 then
													if f < 40067 then
														if f == 35381 then
															K = yG();
															return 2816, K, j, z, A, ...;
														end;
													else
														if f == 44753 then
															if not A[1] then
																for y = j + 1, K[s], 1 do
																	K[y] = nil;
																end;
																K[s] = j;
																K[c] = z;
															end;
															return 57154, K, j, z, A, ...;
														end;
													end;
												else
													if f == 2816 then
														j = K[s];
														return 82470, K, j, z, A, ...;
													end;
												end;
											end;
										end;
										local r = 35381;
										while r do
											r, f, K, j, z = p(r, f, K, j, z, ...);
										end;
										if l then
											return A(l, 1, l.n);
										end;
									end;
									local function yM(y, f, ...)
										local K;
										local j;
										local z;
										local l;
										local A;
										local B = BQ.unpack or qN;
										local function p(...)
											return { n = N("#", ...), ... };
										end;
										local function r(K, j, z, l, B, ...)
											if 43360.5 > K then
												if K > 4540 then
													if K > 21808 then
														if K == 37130 then
															j = yG();
															return 72420, j, z, l, B, ...;
														end;
													else
														if K == 6486 then
															B = yH(yK(y, f, ...));
															return 99359, j, z, l, B, ...;
														end;
													end;
												else
													if K == 2594 then
														l = j[c];
														return 6486, j, z, l, B, ...;
													end;
												end;
											else
												if K > 61005.5 then
													if K > 85889.5 then
														if K == 99359 then
															if not B[1] then
																for y = z + 1, j[s], 1 do
																	j[y] = nil;
																end;
																j[s] = z;
																j[c] = l;
															end;
															return 49591, j, z, l, B, ...;
														end;
													else
														if K == 72420 then
															z = j[s];
															return 2594, j, z, l, B, ...;
														end;
													end;
												else
													if K == 49591 then
														A = p(Xx(B, 1, B[-15125997]));
														return nil, j, z, l, B, ...;
													end;
												end;
											end;
										end;
										local C = 37130;
										while C do
											C, K, j, z, l = r(C, K, j, z, l, ...);
										end;
										if A then
											return B(A, 1, A.n);
										end;
									end;
									local function yu(y)
										local f;
										local K;
										local j = BQ.unpack or qN;
										local function z(...)
											return { n = N("#", ...), ... };
										end;
										local function l(f, j)
											if f < 48821.5 then
												if f == 29324 then
													if CM(y) ~= a then
														K = z();
														return nil, j;
													end;
													return 75501, j;
												end;
											else
												if f > 71910 then
													if f == 75501 then
														j = {};
														return 68319, j;
													end;
												else
													if f == 68319 then
														for f = 1, #y, 1 do
															local K = y:sub(f, f);
															if not mi[XB](Xp, K, 1, true) then
																yX(Xr, 2);
															end;
															if j[K] then
																yX(XH, 2);
															end;
															j[K] = true;
														end;
														return nil, j;
													end;
												end;
											end;
										end;
										local A = 29324;
										while A do
											A, f = l(A, f);
										end;
										if K then
											return j(K, 1, K.n);
										end;
									end;
									local function yk(y, f, K)
										local j;
										local z;
										local l;
										local A;
										local B;
										local p;
										local r;
										local C;
										local E = BQ.unpack or qN;
										local function g(...)
											return { n = N("#", ...), ... };
										end;
										local function I(j, z, l, A, B, p, r, E)
											if j > 60351.5 then
												if j < 78410.5 then
													if j < 68838.5 then
														if j == 65090 then
															for y = 1, #z, 1 do
																local f = z:sub(y, y);
																if f == s then
																	r[y] = p and p[11953363] or R;
																elseif f == S then
																	r[y] = yY;
																elseif f == XL then
																	r[y] = (A and A[4]) or (p and p[9653459]) or -1;
																elseif f == XE then
																	r[y] = B;
																elseif f == Xg then
																	r[y] = p and #((p[14467841] or {})) or 0;
																	r[y + 1] = p and p[2740438] or false;
																else
																	r[y] = nil;
																end;
															end;
															return 9529, z, l, A, B, p, r, E;
														end;
													else
														if 72899.5 > j then
															if j == 72587 then
																z = f;
																return 83609, z, l, A, B, p, r, E;
															end;
														else
															if j == 73212 then
																C = g(Xx(r, 1, E));
																return nil, z, l, A, B, p, r, E;
															end;
														end;
													end;
												else
													if j < 89665.5 then
														if 83919.5 > j then
															if j == 83609 then
																if CM(y) == XK and y < 0 then
																	yX(XI, 2);
																end;
																return 41580, z, l, A, B, p, r, E;
															end;
														else
															if j == 84230 then
																l = yG();
																return 32445, z, l, A, B, p, r, E;
															end;
														end;
													else
														if j > 97061.5 then
															if j == 99022 then
																if CM(y) == XC then
																	local j = yI[y];
																	if not j or j[s] == 0 then
																		C = g(yp(y, f, K));
																		return nil, z, l, A, B, p, r, E;
																	end;
																	local I = Xt(f) or 0;
																	local F;
																	if I == 0 then
																		F = j[j[s]];
																	else
																		F = j[(j[s] - I) + 1];
																	end;
																	local d = K;
																	if CM(d) ~= a then
																		C = g(yp(y, f, K));
																		return nil, z, l, A, B, p, r, E;
																	end;
																	yu(d);
																	if not F then
																		if CM(d) ~= a then
																			C = g(nil);
																			return nil, z, l, A, B, p, r, E;
																		end;
																		local y = {};
																		C = g(Xx(y, 1, #d));
																		return nil, z, l, A, B, p, r, E;
																	end;
																	local m = F[3];
																	local o = {};
																	for y = 1, #d, 1 do
																		local f = d:sub(y, y);
																		if f == s then
																			o[y] = m and m[11953363] or R;
																		elseif f == S then
																			o[y] = yY;
																		elseif f == XL then
																			o[y] = F[4] or (m and m[9653459]) or -1;
																		elseif f == XE then
																			o[y] = F[2];
																		elseif f == Xg then
																			o[y] = m and #((m[14467841] or {})) or 0;
																			o[y + 1] = m and m[2740438] or false;
																		else
																			o[y] = nil;
																		end;
																	end;
																	local D = #d;
																	if d:find(Xg) then
																		D = D + 1;
																	end;
																	C = g(Xx(o, 1, D));
																	return nil, z, l, A, B, p, r, E;
																end;
																return 72587, z, l, A, B, p, r, E;
															end;
														else
															if j == 95101 then
																if z:find(Xg) then
																	E = E + 1;
																end;
																return 73212, z, l, A, B, p, r, E;
															end;
														end;
													end;
												end;
											else
												if j < 23477.5 then
													if 8129 > j then
														if j == 6729 then
															if CM(y) == XK then
																if y == 0 then
																	if CM(z) ~= a then
																		C = g(yp(y, z));
																		return nil, z, l, A, B, p, r, E;
																	end;
																	local f = {};
																	for y = 1, #z, 1 do
																		local K = z:sub(y, y);
																		if K == s then
																			f[y] = D;
																		elseif K == S then
																			f[y] = XQ;
																		elseif K == XL then
																			f[y] = -1;
																		elseif K == XE then
																			f[y] = yk;
																		elseif K == Xg then
																			f[y] = 0;
																		else
																			f[y] = nil;
																		end;
																	end;
																	C = g(Xx(f, 1, #z));
																	return nil, z, l, A, B, p, r, E;
																end;
																A = yZ(l, y);
																if not A then
																	if l[s] > 0 and CM(z) == a then
																		local y = {};
																		local f = #z;
																		if z:find(Xg) then
																			f = f + 1;
																		end;
																		C = g(Xx(y, 1, f));
																		return nil, z, l, A, B, p, r, E;
																	end;
																	C = g(yp(y + 1, z));
																	return nil, z, l, A, B, p, r, E;
																end;
																B = A[2];
															else
																if not yC[y] then
																	C = g(yp(y, z));
																	return nil, z, l, A, B, p, r, E;
																end;
																B = y;
																A = { [2] = y, [3] = yC[y] };
															end;
															return 39769, z, l, A, B, p, r, E;
														end;
													else
														if 12019.5 > j then
															if j == 9529 then
																E = #z;
																return 95101, z, l, A, B, p, r, E;
															end;
														else
															if j == 14510 then
																p = A and A[3];
																return 55613, z, l, A, B, p, r, E;
															end;
														end;
													end;
												else
													if j < 40674.5 then
														if j > 36107 then
															if j == 39769 then
																if CM(z) ~= a then
																	C = g(yp(y, z));
																	return nil, z, l, A, B, p, r, E;
																end;
																return 14510, z, l, A, B, p, r, E;
															end;
														else
															if j == 32445 then
																if CM(y) == XK then
																	local f = yZ(l, 1);
																	local K = f and f[5] or 0;
																	if K > 0 then
																		if y <= K then
																			C = g(yp(y + 1, z));
																			return nil, z, l, A, B, p, r, E;
																		end;
																		y = y - K;
																	end;
																end;
																return 6729, z, l, A, B, p, r, E;
															end;
														end;
													else
														if j < 48596.5 then
															if j == 41580 then
																yu(z);
																return 84230, z, l, A, B, p, r, E;
															end;
														else
															if j == 55613 then
																r = {};
																return 65090, z, l, A, B, p, r, E;
															end;
														end;
													end;
												end;
											end;
										end;
										local F = 99022;
										while F do
											F, j, z, l, A, B, p, r = I(F, j, z, l, A, B, p, r);
										end;
										if C then
											return E(C, 1, C.n);
										end;
									end;
									local function ys(...)
										local y;
										local f;
										local K, j, z;
										local l;
										local A;
										local B;
										local p = BQ.unpack or qN;
										local function r(...)
											return { n = N("#", ...), ... };
										end;
										local function C(y, f, K, j, z, l, A, p, ...)
											if 51759 > y then
												if 20196.5 > y then
													if y > 7543.5 then
														if y == 11747 then
															B = r(BQ[XF](A, Xd) .. Xd);
															return nil, f, K, j, z, l, A, p, ...;
														end;
													else
														if y == 3340 then
															f = yH(...);
															return 65345, f, K, j, z, l, A, p, ...;
														end;
													end;
												else
													if y < 37415.5 then
														if y == 28646 then
															A = {};
															return 46185, f, K, j, z, l, A, p, ...;
														end;
													else
														if y == 46185 then
															if l ~= nil then
																A[#A + 1] = yz(l);
															end;
															return 68870, f, K, j, z, l, A, p, ...;
														end;
													end;
												end;
											else
												if y < 67107.5 then
													if y < 61339 then
														if y == 57333 then
															if CM(K) == XC then
																j = yI[K] or { [s] = 0 };
																l = f[2];
																z = Xt(f[3]) or 0;
															else
																j = yG();
																l = K;
																z = Xt(f[2]) or 1;
															end;
															return 28646, f, K, j, z, l, A, p, ...;
														end;
													else
														if y == 65345 then
															K = f[1];
															return 57333, f, K, j, z, l, A, p, ...;
														end;
													end;
												else
													if y < 73164.5 then
														if y == 68870 then
															p = j[s] - z;
															return 77459, f, K, j, z, l, A, p, ...;
														end;
													else
														if y > 79036.5 then
															if y == 80614 then
																for y = p, 1, -1 do
																	local f = j[y];
																	if f then
																		local y = f[3];
																		local K = y and y[11953363] or R;
																		local j = f[4] or (y and y[9653459]) or 0;
																		local z = ((yY or XT)) .. (U .. j);
																		if K ~= R then
																			z = z .. (XY .. K);
																		end;
																		A[#A + 1] = z;
																	end;
																end;
																return 11747, f, K, j, z, l, A, p, ...;
															end;
														else
															if y == 77459 then
																if l ~= nil or CM(f[1]) ~= XC then
																	p = p + 1;
																end;
																return 80614, f, K, j, z, l, A, p, ...;
															end;
														end;
													end;
												end;
											end;
										end;
										local E = 3340;
										while E do
											E, y, f, K, j, z, l, A = C(E, y, f, K, j, z, l, A, ...);
										end;
										if B then
											return p(B, 1, B.n);
										end;
									end;
									local yc;
									local yS;
									local function yv(y, f, K, j, z, l, A)
										local B, p;
										local r;
										local C, E, g, I, F, m, o, D, V;
										local i;
										local P = 1;
										while true do
											if P <= 2 then
												if P <= 1 then
													if P == 1 then
														B, p = y[3898373], y[10670481];
														P = 2;
													end;
												else
													if P == 2 then
														r = 1;
														P = 3;
													end;
												end;
											else
												if P <= 3 then
													if P == 3 then
														i = K[4];
														P = 4;
													end;
												else
													if P == 4 then
														while true do
															C = B[r];
															r = r + 1;
															E = C[1];
															local P = C[4875535];
															if P and P ~= i then
																i = P;
																K[4] = P;
																yF[e] = P;
															end;
															g = C[5];
															if E < 0 then
																E = -E;
																D = E % 65;
																o = ((E - D)) / 65;
																E = D;
																if o ~= i then
																	i = o;
																	K[4] = o;
																	yF[e] = o;
																end;
															end;
															if E <= 31 then
																if E <= 30 then
																	if E <= 23 then
																		if E <= 3 then
																			if E <= 2 then
																				if E <= 1 then
																					if E == 1 then
																						I = C[2];
																						K[1] = nil;
																						K[2] = nil;
																						K[3] = nil;
																						l[s] = A;
																						return j[g], j[I];
																					else
																						yd(E);
																					end;
																				else
																					if E == 2 then
																						I = C[2];
																						F = C[3];
																						j[g] = j[I] ^ j[F];
																					else
																						yd(E);
																					end;
																				end;
																			else
																				if E == 3 then
																					I = C[2];
																					F = C[3];
																					j[g] = j[I] + j[F];
																				else
																					yd(E);
																				end;
																			end;
																		else
																			if E <= 6 then
																				if E <= 5 then
																					if E <= 4 then
																						if E == 4 then
																							I = C[2];
																							j[g] = not j[I];
																						else
																							yd(E);
																						end;
																					else
																						if E == 5 then
																							I = C[2];
																							F = C[3];
																							j[g] = j[I] > j[F];
																						else
																							yd(E);
																						end;
																					end;
																				else
																					if E == 6 then
																						I = C[2];
																						j[g] = p[I];
																					else
																						yd(E);
																					end;
																				end;
																			else
																				if E <= 13 then
																					if E <= 9 then
																						if E <= 8 then
																							if E <= 7 then
																								if E == 7 then
																									j[g] = yc[d];
																								else
																									yd(E);
																								end;
																							else
																								if E == 8 then
																									I = C[2];
																									F = C[3];
																									j[g] = j[I] .. j[F];
																								else
																									yd(E);
																								end;
																							end;
																						else
																							if E == 9 then
																								I = C[2];
																								F = C[3];
																								o = Xt(j[g]);
																								if o == nil then
																									yX(Xu .. (CM(j[g]) .. Xk), 0);
																								end;
																								j[g] = o;
																								o = Xt(j[I]);
																								if o == nil then
																									yX(Xs .. (CM(j[I]) .. Xk), 0);
																								end;
																								j[I] = o;
																								o = Xt(j[F]);
																								if o == nil then
																									yX(Xc .. (CM(j[F]) .. Xk), 0);
																								end;
																								j[F] = o;
																							else
																								yd(E);
																							end;
																						end;
																					else
																						if E <= 12 then
																							if E <= 11 then
																								if E <= 10 then
																									if E == 10 then
																										I = C[2];
																										F = C[3];
																										j[g] = j[I] - j[F];
																									else
																										yd(E);
																									end;
																								else
																									if E == 11 then
																										j[g] = nil;
																									else
																										yd(E);
																									end;
																								end;
																							else
																								if E == 12 then
																									I = C[2];
																									j[g] = j[I];
																								else
																									yd(E);
																								end;
																							end;
																						else
																							if E == 13 then
																								I = C[2];
																								F = C[3];
																								m = C[4];
																								o = j[I];
																								if g ~= 0 then
																									j[g] = nil;
																								end;
																								if XR and (o == XR and ((j[F[1]] == nil or j[F[1]] == 1))) then
																									if not K[1] then
																										K[1] = XR(K[2]);
																									end;
																									if m == -1 then
																										j[g] = { [-15125997] = 1, K[1] };
																									elseif m == 2 then
																										j[g], j[g + 1] = K[1], nil;
																									elseif m == 1 then
																										j[g] = K[1];
																									end;
																								else
																									local y = yC[o];
																									local f = y == nil and not yL[o];
																									if f then
																										K[5] = ((K[5] or 0)) + 1;
																									end;
																									if m == -1 then
																										j[g] = yH(o(j[F[1]], j[F[2]]));
																									elseif m == 2 then
																										j[g], j[g + 1] = o(j[F[1]], j[F[2]]);
																									elseif m == 1 then
																										j[g] = o(j[F[1]], j[F[2]]);
																									else
																										o(j[F[1]], j[F[2]]);
																									end;
																									if f then
																										K[5] = K[5] - 1;
																									end;
																								end;
																							else
																								yd(E);
																							end;
																						end;
																					end;
																				else
																					if E <= 14 then
																						if E == 14 then
																							I = C[2];
																							F = C[3];
																							m = C[4];
																							if j[m] ~= j[m] then
																								j[g] = false;
																							elseif j[m] > 0 then
																								j[g] = j[I] <= j[F];
																							else
																								j[g] = j[I] >= j[F];
																							end;
																						else
																							yd(E);
																						end;
																					else
																						if E <= 21 then
																							if E <= 17 then
																								if E <= 15 then
																									if E == 15 then
																										K[1] = nil;
																										K[2] = nil;
																										K[3] = nil;
																										l[s] = A;
																										return;
																									else
																										yd(E);
																									end;
																								else
																									if E <= 16 then
																										if E == 16 then
																											I = C[2];
																											if XR and not K[1] then
																												K[1] = XR(K[2]);
																											end;
																											o = K[1][p[I]];
																											if o == XR then
																												o = yc[XG];
																											elseif o == XU then
																												o = yc[XZ];
																											elseif o == yJ then
																												o = yc[Xm];
																											elseif o == yl then
																												o = yc[Xo];
																											elseif o == yq then
																												o = yc[XV];
																											elseif o == yK then
																												o = yc[Xi];
																											elseif o == yX then
																												o = yc[XP];
																											elseif o == yj then
																												o = yc[XM];
																											end;
																											j[g] = o;
																										else
																											yd(E);
																										end;
																									else
																										if E == 17 then
																											I = C[2];
																											F = C[3];
																											j[g] = j[I][F];
																										else
																											yd(E);
																										end;
																									end;
																								end;
																							else
																								if E <= 19 then
																									if E <= 18 then
																										if E == 18 then
																											I = C[2];
																											F = C[3];
																											j[g] = j[I] == j[F];
																										else
																											yd(E);
																										end;
																									else
																										if E == 19 then
																											I = C[2];
																											F = C[3];
																											if CM(F) == XS then
																												for y = 1, #F, 1 do
																													j[g][(I + y) - 1] = j[F[y]];
																												end;
																											else
																												o = j[F];
																												for y = 1, o[-15125997], 1 do
																													j[g][(I + y) - 1] = o[y];
																												end;
																											end;
																										else
																											yd(E);
																										end;
																									end;
																								else
																									if E <= 20 then
																										if E == 20 then
																											I = C[2];
																											f[g][1] = j[I];
																										else
																											yd(E);
																										end;
																									else
																										if E == 21 then
																											I = C[2];
																											m = C[4];
																											o = j[I];
																											if g ~= 0 then
																												j[g] = nil;
																											end;
																											if XR and o == XR then
																												if not K[1] then
																													K[1] = XR(K[2]);
																												end;
																												if m == -1 then
																													j[g] = { [-15125997] = 1, K[1] };
																												elseif m == 2 then
																													j[g], j[g + 1] = K[1], nil;
																												elseif m == 1 then
																													j[g] = K[1];
																												end;
																											else
																												local y = yC[o];
																												local f = y == nil and not yL[o];
																												if f then
																													K[5] = ((K[5] or 0)) + 1;
																												end;
																												if m == -1 then
																													j[g] = yH(o());
																												elseif m == 2 then
																													j[g], j[g + 1] = o();
																												elseif m == 1 then
																													j[g] = o();
																												else
																													o();
																												end;
																												if f then
																													K[5] = K[5] - 1;
																												end;
																											end;
																										else
																											yd(E);
																										end;
																									end;
																								end;
																							end;
																						else
																							if E <= 22 then
																								if E == 22 then
																									I = C[2];
																									F = C[3];
																									m = C[4];
																									o = j[I];
																									if g ~= 0 then
																										j[g] = nil;
																									end;
																									if XR and (o == XR and ((j[F[1]] == nil or j[F[1]] == 1))) then
																										if not K[1] then
																											K[1] = XR(K[2]);
																										end;
																										if m == -1 then
																											j[g] = { [-15125997] = 1, K[1] };
																										elseif m == 2 then
																											j[g], j[g + 1] = K[1], nil;
																										elseif m == 1 then
																											j[g] = K[1];
																										end;
																									else
																										local y = yC[o];
																										local f = y == nil and not yL[o];
																										if f then
																											K[5] = ((K[5] or 0)) + 1;
																										end;
																										if m == -1 then
																											j[g] = yH(o(j[F[1]]));
																										elseif m == 2 then
																											j[g], j[g + 1] = o(j[F[1]]);
																										elseif m == 1 then
																											j[g] = o(j[F[1]]);
																										else
																											o(j[F[1]]);
																										end;
																										if f then
																											K[5] = K[5] - 1;
																										end;
																									end;
																								else
																									yd(E);
																								end;
																							else
																								if E == 23 then
																									I = C[2];
																									if XR and not K[1] then
																										K[1] = XR(K[2]);
																									end;
																									K[1][p[g]] = j[I];
																								else
																									yd(E);
																								end;
																							end;
																						end;
																					end;
																				end;
																			end;
																		end;
																	else
																		if E <= 24 then
																			if E == 24 then
																				I = C[2];
																				F = C[3];
																				j[g] = j[I] * j[F];
																			else
																				yd(E);
																			end;
																		else
																			if E <= 25 then
																				if E == 25 then
																					j[g] = nil;
																					j[g] = {};
																				else
																					yd(E);
																				end;
																			else
																				if E <= 26 then
																					if E == 26 then
																						I = C[2];
																						F = C[3];
																						j[g][j[I]] = j[F];
																					else
																						yd(E);
																					end;
																				else
																					if E <= 28 then
																						if E <= 27 then
																							if E == 27 then
																								I = C[2];
																								j[g] = -j[I];
																							else
																								yd(E);
																							end;
																						else
																							if E == 28 then
																								I = C[2];
																								F = C[3];
																								j[g] = j[I] <= j[F];
																							else
																								yd(E);
																							end;
																						end;
																					else
																						if E <= 29 then
																							if E == 29 then
																								I = C[2];
																								o = ((y[14504425] or {}))[I];
																								local z = o[14136061];
																								D = {};
																								if z then
																									for y = 1, #z, 1 do
																										local K = z[y];
																										if K < 0 then
																											D[y] = f[-K];
																										else
																											D[y] = j[K];
																										end;
																									end;
																								end;
																								if XR and not K[1] then
																									K[1] = XR(K[2]);
																								end;
																								j[g] = yS(o, D, K[1]);
																							else
																								yd(E);
																							end;
																						else
																							if E == 30 then
																								o = j[g];
																								if XR and o == XR then
																									if not K[1] then
																										K[1] = XR(K[2]);
																									end;
																									local y = K[1];
																									K[1] = nil;
																									K[2] = nil;
																									K[3] = nil;
																									l[s] = A;
																									return y;
																								end;
																								if o == K[2] then
																									local f, K = yE(y);
																									j, z = f, K;
																									r = 1;
																								else
																									if yC[o] == nil and not yL[o] then
																										K[5] = ((K[5] or 0)) + 1;
																									end;
																									local y = yH(o());
																									K[1] = nil;
																									K[2] = nil;
																									K[3] = nil;
																									l[s] = A;
																									return Xx(y, 1, y[-15125997]);
																								end;
																							else
																								yd(E);
																							end;
																						end;
																					end;
																				end;
																			end;
																		end;
																	end;
																else
																	if E == 31 then
																		j[g] = nil;
																	else
																		yd(E);
																	end;
																end;
															else
																if E <= 55 then
																	if E <= 39 then
																		if E <= 38 then
																			if E <= 34 then
																				if E <= 32 then
																					if E == 32 then
																						I = C[2];
																						o = j[I];
																						j[g] = nil;
																						j[g] = { o };
																					else
																						yd(E);
																					end;
																				else
																					if E <= 33 then
																						if E == 33 then
																							I = C[2];
																							j[g] = j[I][1];
																						else
																							yd(E);
																						end;
																					else
																						if E == 34 then
																							I = C[2];
																							F = C[3];
																							m = C[4];
																							j[g] = j[I] + j[F];
																							j[g] = j[g] - j[m];
																						else
																							yd(E);
																						end;
																					end;
																				end;
																			else
																				if E <= 36 then
																					if E <= 35 then
																						if E == 35 then
																							r = g;
																						else
																							yd(E);
																						end;
																					else
																						if E == 36 then
																							o = j[g];
																							D = CM(o);
																							if D == XK or D == a or D == Xv then
																								yX(XN .. (D .. Xe), 2);
																							end;
																						else
																							yd(E);
																						end;
																					end;
																				else
																					if E <= 37 then
																						if E == 37 then
																							I = C[2];
																							o = j[g];
																							j[g] = nil;
																							if o then
																								r = I;
																							end;
																						else
																							yd(E);
																						end;
																					else
																						if E == 38 then
																							I = C[2];
																							F = C[3];
																							j[g] = nil;
																						else
																							yd(E);
																						end;
																					end;
																				end;
																			end;
																		else
																			if E == 39 then
																				I = C[2];
																				F = C[3];
																				m = C[4];
																				if F == 0 then
																					o = j[g] + 1;
																					j[g] = o;
																					if o <= j[I] then
																						r = m;
																					end;
																				else
																					o = j[g] + j[F];
																					j[g] = o;
																					if o ~= o then
 
																					elseif j[F] ~= j[F] then
 
																					elseif j[F] > 0 then
																						if o <= j[I] then
																							r = m;
																						end;
																					else
																						if o >= j[I] then
																							r = m;
																						end;
																					end;
																				end;
																			else
																				yd(E);
																			end;
																		end;
																	else
																		if E <= 53 then
																			if E <= 41 then
																				if E <= 40 then
																					if E == 40 then
																						I = C[2];
																						F = C[3];
																						o = { [-15125997] = 0 };
																						for y, f in yf(I) do
																							o[-15125997] = o[-15125997] + 1;
																							o[o[-15125997]] = j[f];
																						end;
																						if F ~= 0 then
																							D = j[F];
																							for y = 1, D[-15125997], 1 do
																								o[-15125997] = o[-15125997] + 1;
																								o[o[-15125997]] = D[y];
																							end;
																						end;
																						j[g] = o;
																					else
																						yd(E);
																					end;
																				else
																					if E == 41 then
																						I = C[2];
																						o = j[g];
																						j[g] = nil;
																						if not o then
																							r = I;
																						end;
																					else
																						yd(E);
																					end;
																				end;
																			else
																				if E <= 42 then
																					if E == 42 then
																						I = C[2];
																						if XR and not K[1] then
																							K[1] = XR(K[2]);
																						end;
																						j[g] = nil;
																						j[g] = K[1][p[I]];
																					else
																						yd(E);
																					end;
																				else
																					if E <= 51 then
																						if E <= 44 then
																							if E <= 43 then
																								if E == 43 then
																									I = C[2];
																									o, D = j[g], j[I];
																									if XR and (o == XR and ((D[-15125997] == 0 or D[1] == nil or D[1] == 1))) then
																										if not K[1] then
																											K[1] = XR(K[2]);
																										end;
																										local y = K[1];
																										K[1] = nil;
																										K[2] = nil;
																										K[3] = nil;
																										l[s] = A;
																										return y;
																									end;
																									if o == K[2] then
																										local f, K = yE(y, Xx(D, 1, D[-15125997]));
																										j, z = f, K;
																										r = 1;
																									else
																										if yC[o] == nil and not yL[o] then
																											K[5] = ((K[5] or 0)) + 1;
																										end;
																										local y = yH(o(Xx(D, 1, D[-15125997])));
																										K[1] = nil;
																										K[2] = nil;
																										K[3] = nil;
																										l[s] = A;
																										return Xx(y, 1, y[-15125997]);
																									end;
																								else
																									yd(E);
																								end;
																							else
																								if E == 44 then
																									I = C[2];
																									j[g] = #j[I];
																								else
																									yd(E);
																								end;
																							end;
																						else
																							if E <= 47 then
																								if E <= 45 then
																									if E == 45 then
																										K[1] = nil;
																										K[2] = nil;
																										K[3] = nil;
																										l[s] = A;
																										return j[g];
																									else
																										yd(E);
																									end;
																								else
																									if E <= 46 then
																										if E == 46 then
																											I = C[2];
																											F = C[3];
																											j[g] = j[I] ~= j[F];
																										else
																											yd(E);
																										end;
																									else
																										if E == 47 then
																											I = C[2];
																											F = C[3];
																											K[1] = nil;
																											K[2] = nil;
																											K[3] = nil;
																											l[s] = A;
																											return j[g], j[I], j[F];
																										else
																											yd(E);
																										end;
																									end;
																								end;
																							else
																								if E <= 49 then
																									if E <= 48 then
																										if E == 48 then
																											I = C[2];
																											F = C[3];
																											j[g] = j[I] < j[F];
																										else
																											yd(E);
																										end;
																									else
																										if E == 49 then
																											I = C[2];
																											F = C[3];
																											j[g] = j[I] / j[F];
																										else
																											yd(E);
																										end;
																									end;
																								else
																									if E <= 50 then
																										if E == 50 then
																											I = C[2];
																											F = C[3];
																											m = C[4];
																											o = j[g];
																											D = j[I];
																											V = j[F];
																											local y, f;
																											if Xn and o == Xn then
																												y, f = Xn(D, V);
																											elseif XR and (o == XR and ((D == nil or D == 1))) then
																												if not K[1] then
																													K[1] = XR(K[2]);
																												end;
																												y, f = K[1], nil;
																											else
																												local j = yC[o];
																												local z = j == nil and not yL[o];
																												local A;
																												if j ~= nil then
																													A = l[c] or 0;
																													l[c] = A + 2;
																													if l[c] > 1000000 then
																														yX(Xa, 2);
																													end;
																												end;
																												if z then
																													K[5] = ((K[5] or 0)) + 1;
																												end;
																												y, f = o(D, V);
																												if z then
																													K[5] = K[5] - 1;
																												end;
																												if A then
																													l[c] = A;
																												end;
																											end;
																											if y == nil then
																												r = m[1];
																											else
																												j[F] = y;
																												o = m[2];
																												if o < 0 then
																													j[-o] = { y };
																												else
																													j[o] = y;
																												end;
																												o = m[3];
																												if o < 0 then
																													j[-o] = { f };
																												else
																													j[o] = f;
																												end;
																												if m[4] ~= 0 then
																													r = m[4];
																												end;
																											end;
																										else
																											yd(E);
																										end;
																									else
																										if E == 51 then
																											I = C[2];
																											F = C[3];
																											m = C[4];
																											o = j[I];
																											if g ~= 0 then
																												j[g] = nil;
																											end;
																											if XR and (o == XR and ((j[F[1]] == nil or j[F[1]] == 1))) then
																												if not K[1] then
																													K[1] = XR(K[2]);
																												end;
																												if m == -1 then
																													j[g] = { [-15125997] = 1, K[1] };
																												elseif m == 2 then
																													j[g], j[g + 1] = K[1], nil;
																												elseif m == 1 then
																													j[g] = K[1];
																												end;
																											else
																												local y = yC[o];
																												local f = y == nil and not yL[o];
																												if f then
																													K[5] = ((K[5] or 0)) + 1;
																												end;
																												if m == -1 then
																													j[g] = yH(o(j[F[1]], j[F[2]], j[F[3]]));
																												elseif m == 2 then
																													j[g], j[g + 1] = o(j[F[1]], j[F[2]], j[F[3]]);
																												elseif m == 1 then
																													j[g] = o(j[F[1]], j[F[2]], j[F[3]]);
																												else
																													o(j[F[1]], j[F[2]], j[F[3]]);
																												end;
																												if f then
																													K[5] = K[5] - 1;
																												end;
																											end;
																										else
																											yd(E);
																										end;
																									end;
																								end;
																							end;
																						end;
																					else
																						if E <= 52 then
																							if E == 52 then
																								I = C[2];
																								F = C[3];
																								j[g] = j[I] % j[F];
																							else
																								yd(E);
																							end;
																						else
																							if E == 53 then
																								I = C[2];
																								j[g] = f[I][1];
																							else
																								yd(E);
																							end;
																						end;
																					end;
																				end;
																			end;
																		else
																			if E <= 54 then
																				if E == 54 then
																					for y = 1, #g, 1 do
																						j[g[y]] = nil;
																					end;
																				else
																					yd(E);
																				end;
																			else
																				if E == 55 then
																					I = C[2];
																					o = j[g];
																					if XR and (o == XR and ((j[I[1]] == nil or j[I[1]] == 1))) then
																						if not K[1] then
																							K[1] = XR(K[2]);
																						end;
																						local y = K[1];
																						K[1] = nil;
																						K[2] = nil;
																						K[3] = nil;
																						l[s] = A;
																						return y;
																					end;
																					if o == K[2] then
																						local f, K = yE(y, j[I[1]], j[I[2]]);
																						j, z = f, K;
																						r = 1;
																					else
																						if yC[o] == nil and not yL[o] then
																							K[5] = ((K[5] or 0)) + 1;
																						end;
																						local y = yH(o(j[I[1]], j[I[2]]));
																						K[1] = nil;
																						K[2] = nil;
																						K[3] = nil;
																						l[s] = A;
																						return Xx(y, 1, y[-15125997]);
																					end;
																				else
																					yd(E);
																				end;
																			end;
																		end;
																	end;
																else
																	if E <= 56 then
																		if E == 56 then
																			I = C[2];
																			F = C[3];
																			if g ~= I and g ~= F then
																				j[g] = nil;
																			end;
																			j[g] = j[I][j[F]];
																		else
																			yd(E);
																		end;
																	else
																		if E <= 60 then
																			if E <= 58 then
																				if E <= 57 then
																					if E == 57 then
																						o = j[g];
																						K[1] = nil;
																						K[2] = nil;
																						K[3] = nil;
																						l[s] = A;
																						return Xx(o, 1, o[-15125997]);
																					else
																						yd(E);
																					end;
																				else
																					if E == 58 then
																						I = C[2];
																						o = j[g];
																						if XR and (o == XR and ((j[I[1]] == nil or j[I[1]] == 1))) then
																							if not K[1] then
																								K[1] = XR(K[2]);
																							end;
																							local y = K[1];
																							K[1] = nil;
																							K[2] = nil;
																							K[3] = nil;
																							l[s] = A;
																							return y;
																						end;
																						if o == K[2] then
																							local f, K = yE(y, j[I[1]]);
																							j, z = f, K;
																							r = 1;
																						else
																							if yC[o] == nil and not yL[o] then
																								K[5] = ((K[5] or 0)) + 1;
																							end;
																							local y = yH(o(j[I[1]]));
																							K[1] = nil;
																							K[2] = nil;
																							K[3] = nil;
																							l[s] = A;
																							return Xx(y, 1, y[-15125997]);
																						end;
																					else
																						yd(E);
																					end;
																				end;
																			else
																				if E <= 59 then
																					if E == 59 then
																						I = C[2];
																						F = C[3];
																						o = j[g];
																						if o == nil then
																							D = j[I];
																							V = j[F];
																							if CM(D) == XS or CM(D) == a or CM(D) == Xw then
																								yX(Xb .. (V .. (XW .. CM(D))), 2);
																							end;
																						end;
																					else
																						yd(E);
																					end;
																				else
																					if E == 60 then
																						I = C[2];
																						F = C[3];
																						m = C[4];
																						o, D = j[I], j[F];
																						if g ~= 0 then
																							j[g] = nil;
																						end;
																						if XR and (o == XR and ((D[-15125997] == 0 or D[1] == nil or D[1] == 1))) then
																							if not K[1] then
																								K[1] = XR(K[2]);
																							end;
																							if m == -1 then
																								j[g] = { [-15125997] = 1, K[1] };
																							elseif m == 1 then
																								j[g] = K[1];
																							end;
																						else
																							local y = yC[o] == nil and not yL[o];
																							local f, z;
																							if yC[o] ~= nil then
																								f = l[c] or 0;
																								z = D[-15125997];
																								l[c] = f + z;
																								if l[c] > 1000000 then
																									yX(Xa, 2);
																								end;
																							end;
																							if y then
																								K[5] = ((K[5] or 0)) + 1;
																							end;
																							if m == -1 then
																								j[g] = yH(o(Xx(D, 1, D[-15125997])));
																							elseif m == 1 then
																								j[g] = o(Xx(D, 1, D[-15125997]));
																							else
																								o(Xx(D, 1, D[-15125997]));
																							end;
																							if y then
																								K[5] = K[5] - 1;
																							end;
																							if f then
																								l[c] = f;
																							end;
																						end;
																					else
																						yd(E);
																					end;
																				end;
																			end;
																		else
																			if E <= 62 then
																				if E <= 61 then
																					if E == 61 then
																						I = C[2];
																						o = j[g];
																						if XR and (o == XR and ((j[I[1]] == nil or j[I[1]] == 1))) then
																							if not K[1] then
																								K[1] = XR(K[2]);
																							end;
																							local y = K[1];
																							K[1] = nil;
																							K[2] = nil;
																							K[3] = nil;
																							l[s] = A;
																							return y;
																						end;
																						if o == K[2] then
																							local f, K = yE(y, j[I[1]], j[I[2]], j[I[3]]);
																							j, z = f, K;
																							r = 1;
																						else
																							if yC[o] == nil and not yL[o] then
																								K[5] = ((K[5] or 0)) + 1;
																							end;
																							local y = yH(o(j[I[1]], j[I[2]], j[I[3]]));
																							K[1] = nil;
																							K[2] = nil;
																							K[3] = nil;
																							l[s] = A;
																							return Xx(y, 1, y[-15125997]);
																						end;
																					else
																						yd(E);
																					end;
																				else
																					if E == 62 then
																						I = C[2];
																						F = C[3];
																						j[g] = j[I] >= j[F];
																					else
																						yd(E);
																					end;
																				end;
																			else
																				if E <= 63 then
																					if E == 63 then
																						I = C[2];
																						j[g][1] = j[I];
																					else
																						yd(E);
																					end;
																				else
																					if E == 64 then
																						j[g] = z;
																					else
																						yd(E);
																					end;
																				end;
																			end;
																		end;
																	end;
																end;
															end;
														end;
														P = 0;
													end;
												end;
											end;
											if P == 0 then
												break;
											end;
										end;
									end;
									local yN;
									local ye;
									local ya = 1;
									while true do
										if ya <= 22 then
											if ya <= 11 then
												if ya <= 5 then
													if ya <= 2 then
														if ya <= 1 then
															if ya == 1 then
																I = z;
																ya = 2;
															end;
														else
															if ya == 2 then
																F, d, m, o, D, V, i, P, k, s, c, S, v, e, a, b, R, U, x, n, t, XX, Xy, Xf, Xq, XK, Xj, Xz, XT, Xl, XJ, XA, XB, Xp, Xr, XH, XC, XL, XE, Xg, XI, XQ, XY, XF, Xd, XG, XZ, Xm, XO, Xo, Xh, XD, XV, Xi, XP, XM, Xu, Xk, Xs, Xc, XS, Xv, XN, Xe, Xa, Xw, Xb, XW = I[1], I[2], I[3], I[4], I[5], I[6], I[7], I[8], I[9], I[10], I[11], I[12], I[13], I[14], I[15], I[16], I[17], I[18], I[19], I[20], I[21], I[22], I[23], I[24], I[25], I[26], I[27], I[28], I[29], I[30], I[31], I[32], I[33], I[34], I[35], I[36], I[37], I[38], I[39], I[40], I[41], I[42], I[43], I[44], I[45], I[46], I[47], I[48], I[49], I[50], I[51], I[52], I[53], I[54], I[55], I[56], I[57], I[58], I[59], I[60], I[61], I[62], I[63], I[64], I[65], I[66], I[67], I[68];
																ya = 3;
															end;
														end;
													else
														if ya <= 3 then
															if ya == 3 then
																XR, XU = f, j;
																ya = 4;
															end;
														else
															if ya <= 4 then
																if ya == 4 then
																	Xx = l or BQ[F];
																	ya = 5;
																end;
															else
																if ya == 5 then
																	Xn = O;
																	ya = 6;
																end;
															end;
														end;
													end;
												else
													if ya <= 8 then
														if ya <= 6 then
															if ya == 6 then
																Xt, yX = g, A;
																ya = 7;
															end;
														else
															if ya <= 7 then
																if ya == 7 then
																	yy, yf = r, X;
																	ya = 8;
																end;
															else
																if ya == 8 then
																	yq, yK = w, Bh;
																	ya = 9;
																end;
															end;
														end;
													else
														if ya <= 9 then
															if ya == 9 then
																yj = Z;
																ya = 10;
															end;
														else
															if ya <= 10 then
																if ya == 10 then
																	yz = HD;
																	ya = 11;
																end;
															else
																if ya == 11 then
																	yT = BQ and BQ[d];
																	ya = 12;
																end;
															end;
														end;
													end;
												end;
											else
												if ya <= 16 then
													if ya <= 13 then
														if ya <= 12 then
															if ya == 12 then
																yl = Q;
																ya = 13;
															end;
														else
															if ya == 13 then
																yJ = q or M;
																ya = 14;
															end;
														end;
													else
														if ya <= 14 then
															if ya == 14 then
																yA = T and T[m];
																ya = 15;
															end;
														else
															if ya <= 15 then
																if ya == 15 then
																	yB = BQ[o];
																	ya = 16;
																end;
															else
																if ya == 16 then
																	yp = yl and yl[D];
																	ya = 17;
																end;
															end;
														end;
													end;
												else
													if ya <= 19 then
														if ya <= 17 then
															if ya == 17 then
																yr = yl and yl[V];
																ya = 18;
															end;
														else
															if ya <= 18 then
																if ya == 18 then
																	yC = p({}, { [P] = k });
																	ya = 19;
																end;
															else
																if ya == 19 then
																	yL = {};
																	ya = 20;
																end;
															end;
														end;
													else
														if ya <= 20 then
															if ya == 20 then
																yg = { [s] = 0, [c] = 0 };
																ya = 21;
															end;
														else
															if ya <= 21 then
																if ya == 21 then
																	yI = p({}, { [P] = k });
																	ya = 22;
																end;
															else
																if ya == 22 then
																	yQ = XR and XR(1) or K or Y;
																	ya = 23;
																end;
															end;
														end;
													end;
												end;
											end;
										else
											if ya <= 33 then
												if ya <= 27 then
													if ya <= 24 then
														if ya <= 23 then
															if ya == 23 then
																yY = (yp and yp(1, S)) or v;
																ya = 24;
															end;
														else
															if ya == 24 then
																__Prometheus0x5b_line_state = { [e] = 1 };
																ya = 25;
															end;
														end;
													else
														if ya <= 25 then
															if ya == 25 then
																yF = __Prometheus0x5b_line_state;
																ya = 26;
															end;
														else
															if ya <= 26 then
																if ya == 26 then
																	__Prometheus0x5b_map_error = function(y)
																			local f;
																			local K;
																			local j = BQ.unpack or qN;
																			local function z(...)
																				return { n = N("#", ...), ... };
																			end;
																			local function l(f, j)
																				if f > 38648 then
																					if 62699.5 > f then
																						if f == 47178 then
																							if CM(y) ~= a then
																								K = z(y);
																								return nil, j;
																							end;
																							return 19679, j;
																						end;
																					else
																						if f == 78221 then
																							K = z(yY .. (U .. (yF[e] .. (x .. (HD(yF[n]) .. (t .. j))))));
																							return nil, j;
																						end;
																					end;
																				else
																					if f < 24898.5 then
																						if f == 19679 then
																							j = y:gsub(b, R, 1);
																							return 30118, j;
																						end;
																					else
																						if f == 30118 then
																							if j == y then
																								K = z(y);
																								return nil, j;
																							end;
																							return 78221, j;
																						end;
																					end;
																				end;
																			end;
																			local A = 47178;
																			while A do
																				A, f = l(A, f);
																			end;
																			if K then
																				return j(K, 1, K.n);
																			end;
																		end;
																	ya = 27;
																end;
															else
																if ya == 27 then
																	yc = {
																			[XG] = yo,
																			[XZ] = yh,
																			[Xm] = yD,
																			[XO] = yD,
																			[Xo] = p({ [D] = yk, [V] = ys, [Xh] = yk }, { [XD] = yl }),
																			[XV] = yP,
																			[Xi] = yM,
																			[XP] = yV,
																			[XM] = yi,
																			[d] = yO,
																		};
																	ya = 28;
																end;
															end;
														end;
													end;
												else
													if ya <= 30 then
														if ya <= 28 then
															if ya == 28 then
																yL[yc[XG]] = true;
																ya = 29;
															end;
														else
															if ya <= 29 then
																if ya == 29 then
																	yL[yc[XZ]] = true;
																	ya = 30;
																end;
															else
																if ya == 30 then
																	yL[yc[Xm]] = true;
																	ya = 31;
																end;
															end;
														end;
													else
														if ya <= 31 then
															if ya == 31 then
																yL[yc[XO]] = true;
																ya = 32;
															end;
														else
															if ya <= 32 then
																if ya == 32 then
																	yL[yc[XV]] = true;
																	ya = 33;
																end;
															else
																if ya == 33 then
																	yL[yc[Xi]] = true;
																	ya = 34;
																end;
															end;
														end;
													end;
												end;
											else
												if ya <= 39 then
													if ya <= 36 then
														if ya <= 34 then
															if ya == 34 then
																yL[yc[XP]] = true;
																ya = 35;
															end;
														else
															if ya <= 35 then
																if ya == 35 then
																	yL[yc[XM]] = true;
																	ya = 36;
																end;
															else
																if ya == 36 then
																	yL[yc[d]] = true;
																	ya = 37;
																end;
															end;
														end;
													else
														if ya <= 37 then
															if ya == 37 then
																yL[yc[Xo]] = true;
																ya = 38;
															end;
														else
															if ya <= 38 then
																if ya == 38 then
																	yL[yc[Xo][D]] = true;
																	ya = 39;
																end;
															else
																if ya == 39 then
																	yL[yc[Xo][V]] = true;
																	ya = 40;
																end;
															end;
														end;
													end;
												else
													if ya <= 42 then
														if ya <= 40 then
															if ya == 40 then
																yL[yc[Xo][Xh]] = true;
																ya = 41;
															end;
														else
															if ya <= 41 then
																if ya == 41 then
																	yE = function(y, ...)
																			local f;
																			local K;
																			local j;
																			local z;
																			local l;
																			local A = BQ.unpack or qN;
																			local function B(...)
																				return { n = N("#", ...), ... };
																			end;
																			local function p(f, K, j, z, A, ...)
																				if f > 31798 then
																					if f < 74463 then
																						if f == 56085 then
																							K = y[14467841];
																							return 7511, K, j, z, A, ...;
																						end;
																					else
																						if f == 92841 then
																							l = B(z, A);
																							return nil, K, j, z, A, ...;
																						end;
																					end;
																				else
																					if f > 5723 then
																						if f == 7511 then
																							j = K and #K or 0;
																							return 3935, K, j, z, A, ...;
																						end;
																					else
																						if f == 3935 then
																							if not y[2740438] and j <= 3 then
																								z = yB and yB(y[14437437] or 0) or {};
																								if j == 0 then
																									l = B(z);
																									return nil, K, j, z, A, ...;
																								end;
																								local f, p, r = ...;
																								local C = K[1];
																								if C < 0 then
																									z[-C] = { f };
																								else
																									z[C] = f;
																								end;
																								if j >= 2 then
																									local y = K[2];
																									if y < 0 then
																										z[-y] = { p };
																									else
																										z[y] = p;
																									end;
																								end;
																								if j == 3 then
																									local y = K[3];
																									if y < 0 then
																										z[-y] = { r };
																									else
																										z[y] = r;
																									end;
																								end;
																							else
																								local f = yH(...);
																								z = yB and yB(y[14437437] or 0) or {};
																								for y = 1, j, 1 do
																									local j = K[y];
																									local l = f[y];
																									if j < 0 then
																										z[-j] = { l };
																									else
																										z[j] = l;
																									end;
																								end;
																								A = { [-15125997] = 0 };
																								if y[2740438] then
																									local y = j + 1;
																									if f[-15125997] > j then
																										A[-15125997] = f[-15125997] - j;
																									end;
																									for K = 1, A[-15125997], 1 do
																										A[K] = f[(y + K) - 1];
																									end;
																								end;
																								f = nil;
																							end;
																							return 92841, K, j, z, A, ...;
																						end;
																					end;
																				end;
																			end;
																			local r = 56085;
																			while r do
																				r, f, K, j, z = p(r, f, K, j, z, ...);
																			end;
																			if l then
																				return A(l, 1, l.n);
																			end;
																		end;
																	ya = 42;
																end;
															else
																if ya == 42 then
																	yS = function(y, f, K)
																			local j;
																			local z;
																			local l = BQ.unpack or qN;
																			local function A(...)
																				return { n = N("#", ...), ... };
																			end;
																			local function B(l)
																				if l > 16560 then
																					if l > 38813 then
																						if l == 57428 then
																							z = A(j);
																							return nil;
																						end;
																					else
																						if l == 20198 then
																							yC[j] = y;
																							return 57428;
																						end;
																					end;
																				else
																					if l == 12922 then
																						if XR and XU then
																							j = function(...)
																									local K;
																									local z;
																									local l;
																									local A, B;
																									local p;
																									local r = BQ.unpack or qN;
																									local function C(...)
																										return { n = N("#", ...), ... };
																									end;
																									local function E(K, z, l, A, B, r, ...)
																										if K > 36703.5 then
																											if K < 66672 then
																												if K < 46364.5 then
																													if K == 43449 then
																														A[2] = j;
																														return 74912, z, l, A, B, r, ...;
																													end;
																												else
																													if 53856 > K then
																														if K == 49280 then
																															if not A then
																																A = {};
																																z[l + 1] = A;
																															end;
																															return 29958, z, l, A, B, r, ...;
																														end;
																													else
																														if K == 58432 then
																															B, r = yE(y, ...);
																															return 3405, z, l, A, B, r, ...;
																														end;
																													end;
																												end;
																											else
																												if 76020 > K then
																													if K == 74912 then
																														A[3] = y;
																														return 80930, z, l, A, B, r, ...;
																													end;
																												else
																													if 79029 > K then
																														if K == 77128 then
																															A = z[l + 1];
																															return 49280, z, l, A, B, r, ...;
																														end;
																													else
																														if K == 80930 then
																															A[4] = nil;
																															return 11238, z, l, A, B, r, ...;
																														end;
																													end;
																												end;
																											end;
																										else
																											if 11969 > K then
																												if 3620.5 > K then
																													if K == 3405 then
																														p = C(yv(y, f, A, B, r, z, l));
																														return nil, z, l, A, B, r, ...;
																													end;
																												else
																													if K > 7537 then
																														if K == 11238 then
																															A[5] = nil;
																															return 27406, z, l, A, B, r, ...;
																														end;
																													else
																														if K == 3836 then
																															l = z[s];
																															return 77128, z, l, A, B, r, ...;
																														end;
																													end;
																												end;
																											else
																												if 20053 > K then
																													if K == 12700 then
																														z = yG();
																														return 3836, z, l, A, B, r, ...;
																													end;
																												else
																													if K < 28682 then
																														if K == 27406 then
																															z[s] = l + 1;
																															return 58432, z, l, A, B, r, ...;
																														end;
																													else
																														if K == 29958 then
																															A[1] = false;
																															return 43449, z, l, A, B, r, ...;
																														end;
																													end;
																												end;
																											end;
																										end;
																									end;
																									local g = 12700;
																									while g do
																										g, K, z, l, A, B = E(g, K, z, l, A, B, ...);
																									end;
																									if p then
																										return r(p, 1, p.n);
																									end;
																								end;
																							if K ~= yQ then
																								XU(j, K);
																							end;
																						else
																							j = function(...)
																									local z;
																									local l;
																									local A;
																									local B, p;
																									local r;
																									local C = BQ.unpack or qN;
																									local function E(...)
																										return { n = N("#", ...), ... };
																									end;
																									local function g(z, l, A, B, p, C, ...)
																										if z > 61675.5 then
																											if 74684.5 > z then
																												if 68550.5 > z then
																													if z == 68476 then
																														B[5] = nil;
																														return 75868, l, A, B, p, C, ...;
																													end;
																												else
																													if 71063 > z then
																														if z == 68625 then
																															B[3] = y;
																															return 41760, l, A, B, p, C, ...;
																														end;
																													else
																														if z == 73501 then
																															B[1] = K;
																															return 32516, l, A, B, p, C, ...;
																														end;
																													end;
																												end;
																											else
																												if z > 76491 then
																													if 79685.5 > z then
																														if z == 77114 then
																															if not B then
																																B = {};
																																l[A + 1] = B;
																															end;
																															return 73501, l, A, B, p, C, ...;
																														end;
																													else
																														if z == 82257 then
																															r = E(yv(y, f, B, p, C, l, A));
																															return nil, l, A, B, p, C, ...;
																														end;
																													end;
																												else
																													if z == 75868 then
																														l[s] = A + 1;
																														return 40340, l, A, B, p, C, ...;
																													end;
																												end;
																											end;
																										else
																											if z > 40961 then
																												if 41671 > z then
																													if z == 41582 then
																														A = l[s];
																														return 54875, l, A, B, p, C, ...;
																													end;
																												else
																													if z > 48317.5 then
																														if z == 54875 then
																															B = l[A + 1];
																															return 77114, l, A, B, p, C, ...;
																														end;
																													else
																														if z == 41760 then
																															B[4] = nil;
																															return 68476, l, A, B, p, C, ...;
																														end;
																													end;
																												end;
																											else
																												if 35856.5 > z then
																													if z == 32516 then
																														B[2] = j;
																														return 68625, l, A, B, p, C, ...;
																													end;
																												else
																													if z < 39768.5 then
																														if z == 39197 then
																															l = yG();
																															return 41582, l, A, B, p, C, ...;
																														end;
																													else
																														if z == 40340 then
																															p, C = yE(y, ...);
																															return 82257, l, A, B, p, C, ...;
																														end;
																													end;
																												end;
																											end;
																										end;
																									end;
																									local I = 39197;
																									while I do
																										I, z, l, A, B, p = g(I, z, l, A, B, p, ...);
																									end;
																									if r then
																										return C(r, 1, r.n);
																									end;
																								end;
																						end;
																						return 20198;
																					end;
																				end;
																			end;
																			local p = 12922;
																			while p do
																				p = B(p);
																			end;
																			if z then
																				return l(z, 1, z.n);
																			end;
																		end;
																	ya = 43;
																end;
															end;
														end;
													else
														if ya <= 43 then
															if ya == 43 then
																yN = XR and XR(1) or K or Y;
																ya = 44;
															end;
														else
															if ya <= 44 then
																if ya == 44 then
																	ye = yS(y[1], {}, yN);
																	ya = 45;
																end;
															else
																if ya == 45 then
																	return ye(...);
																end;
															end;
														end;
													end;
												end;
											end;
										end;
										if ya == 0 then
											break;
										end;
									end;
								end))(I({
									{
										{ 9, 0x2, 0x15 },
										{ 0x1c, 9, 0 },
										{ 0X23, 3, 0 },
										{
											29,
											0X3,
											12,
											1,
										},
										{ 0X16, 1, 1 },
										{ 13, 0X2, 5 },
										{ 21, 2, 0X7 },
										{ 17, 0x4, 73 },
										{ 0X27, 3, 0x2 },
										{
											0X5,
											0x6,
											0x1A,
											0X1,
										},
										{ 48, 1, 17 },
										{ 12, 6, 30 },
										{ 0x2C, 1, 0X11 },
										{ 13, 4, 24 },
										{ 38, 1, 1 },
										{ 0xd, 0X7, 0x1b },
										{ 0X1, 0x4, -0X1 },
										{
											0xA,
											0X853ed2,
											29,
											0X1,
										},
										{ 0X17, 0X1, 0X1 },
										{
											42,
											5,
											0X2d,
											1,
										},
										{
											29,
											6,
											5,
											1,
										},
										{ 0Xe, 2, 4 },
										{
											0x5,
											0X3,
											20,
											1,
										},
										{ 46, 2, 5 },
										{ 2, 3, 0 },
										{ 0x10, 0X2, 28 },
										{
											0x2f,
											8732370,
											11,
											0x1,
										},
										{ 46, 0X3, 0X10 },
										{ 0X11, 0X2, 0X4E },
										{ 44, 0x2, 16 },
										{ 2, 0x1, 0x3 },
										{ 0x10, 3, 20 },
										{
											0x1d,
											8,
											43,
											1,
										},
										{ 0XC, 0x4, 31 },
										{
											11,
											0X6,
											8,
											0x1,
										},
										{
											11,
											5,
											16,
											0X1,
										},
										{ 0X27, 0X4e, 43 },
										{ 0x14, 2, 0x6 },
										{
											0x2A,
											0x4,
											35,
											0x1,
										},
										{
											10,
											14504425,
											34,
											1,
										},
									},
									{
										{ 13, 3, 0x10 },
										{ 29, 0X1, 82 },
										{ 40, 0X2, 0Xa50530 },
										{ 0x1c, 3, K[j(f(0xe09f), 0x9aD1703B20F)] },
										{ 39, 17, 0x1f },
										{ 38, 0x4, 11 },
										{ 21, 0x3, 0X2 },
										{ 0x1E, 3898373, K[j(f(57489), 0x1A5b7e9B3D74)] },
										{ 47, 0xdC4C3d, 19 },
										{ 0x1, 0x2, 0X1 },
										{ 39, 0x40, 0x29 },
										{ 0XC, 0X3, 0x10 },
										{ 2, 4, 0X6 },
										{ 0X24, 0x2, 15 },
										{ 39, 4, 10 },
										{ 0X1A, 0x2, 0x14 },
										{
											0x5,
											1,
											0x18,
											0X1,
										},
										{ 0X1b, 0x13, 0X7 },
										{ 0x29, 0x1, 0xe },
										{ 0x27, 0X8, 24 },
										{ 3, 0X11, 0X11 },
										{ 45, 1, 21 },
										{ 39, 0X28, 35 },
										{
											0xA,
											0Xa2d191,
											28,
											0x1,
										},
										{ 0X23, 2, 1 },
										{
											0x5,
											10,
											6,
											1,
										},
										{ 0X2E, 0x6, 21 },
										{ 1, 0x1, 0 },
										{
											30,
											14467841,
											22,
											1,
										},
										{
											19,
											1,
											32,
											1,
										},
										{ 0X27, 58, 40 },
										{
											5,
											0X5,
											44,
											0X1,
										},
										{ 0x3, 0x13, 18 },
										{
											7,
											0X1,
											25,
											0X1,
										},
										{ 27, 5, 0x4 },
										{ 0Xc, 2, 0x5 },
										{ 28, 2, 0x1 },
										{ 28, 5, K[j(f(57478), 0x167D0aa72465)] },
										{ 0X1F, 0X1, 0xc },
										{ 0xc, 0x7, 83 },
									},
									{
										{
											43,
											1,
											0X25,
											0X1,
										},
										{ 0xa, 0XDC4C3d, 20 },
										{ 35, 0x1, 0x3 },
										{ 0Xa, 0X934Cd3, 1 },
										{
											42,
											3,
											0Xd,
											1,
										},
										{ 26, 0x1, 11 },
										{ 0X4, 1, 5 },
										{ 25, 2, 7 },
										{ 28, 0X8, K[j(f(57441), 8436607293839)] },
										{ 39, 16, 29 },
										{
											0x2f,
											0XA2d191,
											38,
											0x1,
										},
										{
											0x5,
											8,
											0X4,
											0x1,
										},
										{
											0x13,
											0X2,
											0X9,
											0x1,
										},
										{ 0X11, 3, 0x14 },
										{ 47, 9653459, 2 },
										{
											0x2F,
											0xdcc301,
											0X12,
											1,
										},
										{ 3, 48, 24 },
										{ 0x3, 26, 20 },
										{ 0x1C, 10, K[j(f(0Xe071), 33907056230607)] },
										{ 0X27, 57, 39 },
										{ 39, 0xA, 27 },
										{
											0x22,
											0X1,
											0X2f,
											1,
										},
										{ 29, 2, 0X7 },
										{
											0XB,
											4,
											0X2,
											0X1,
										},
										{ 0X1c, 0X4, K[j(f(0Xe063), 28948425610812)] },
										{ 0X14, 1, 0x1 },
										{
											0X1D,
											0X7,
											0x27,
											0X1,
										},
										{ 45, 4, 24 },
										{ 3, 25, 0x13 },
										{ 28, 0X6, K[j(f(0xE076), 0x15A4F7B6842d)] },
										{
											0x1E,
											8732370,
											42,
											0x1,
										},
										{
											0x13,
											0x3,
											36,
											1,
										},
										{
											34,
											2,
											0X1E,
											1,
										},
										{ 27, 0X4, 3 },
										{ 0x26, 3, 7 },
										{ 25, 0X4, 0XB },
										{ 0xc, 1, 0X41 },
										{ 45, 0X2, 0X30 },
										{ 21, 0X1, 1 },
										{ 0X2e, 1, 0X41 },
									},
									{
										{ 16, 0X4, 14 },
										{
											0x5,
											4,
											0x30,
											0x1,
										},
										{ 0x27, 0X7, 0XD },
										{ 0Xd, 6, 0X1a },
										{ 24, 0x2, 5 },
										{ 16, 0x1, 17 },
										{ 46, 0x7, 0Xf },
										{ 0x26, 2, 3 },
										{ 0X3, 1, 0xE },
										{ 0xa, 3898373, K[j(f(0Xe05E), 28714552336430)] },
										{
											0Xf,
											0X1,
											0X15,
											1,
										},
										{ 36, 0X1, 0X12 },
										{
											0xB,
											8,
											15,
											0x1,
										},
										{ 30, 0x934cD3, 13 },
										{
											8,
											1,
											31,
											1,
										},
										{ 0X19, 5, 0x2 },
										{ 22, 0x2, 2 },
										{ 25, 1, 0x1 },
										{ 0x19, 3, 0X2 },
										{ 37, 0x1, 0X1 },
										{ 0X25, 4, 14 },
										{ 46, 5, 29 },
										{
											29,
											4,
											1,
											0X1,
										},
										{ 0x1, 0x3, 0 },
										{ 32, 0x2, 0X4 },
										{ 0xA, 0X29d0d6, true },
										{ 32, 1, 0x3 },
										{ 24, 0x1, 0x4 },
										{
											5,
											9,
											0x21,
											0X1,
										},
										{ 0x2a, 2, 0X6 },
										{ 0x2f, 3898373, K[j(f(0Xe083), 0X130D3C8155F8)] },
										{
											30,
											10670481,
											0x17,
											1,
										},
										{ 0X2, 2, 1 },
										{ 3, 43, 21 },
										{
											11,
											0X3,
											0x2E,
											1,
										},
										{ 21, 5, 2 },
										{ 6, 0X1, 0xa },
										{
											0Xb,
											0X7,
											0x1B,
											1,
										},
										{ 0X11, 1, 0X15 },
										{ 0Xd, 0x1, 0x41 },
									},
									{
										{ 0X1C, 0x1, 4 },
										{ 0x2D, 3, 23 },
										{ 0xb, 0x1, 0x1C },
										{ 11, 0X2, 0X6 },
										{ 37, 0X3, 0x2 },
										{ 39, 0x1, 0x1 },
										{ 0x4, 2, 0X8 },
										{ 0X27, 24, 0X21 },
										{
											0X2a,
											0X8,
											7,
											0X1,
										},
										{ 18, 0x1, 0x1 },
										{
											0X1d,
											5,
											0X11,
											0X1,
										},
										{ 30, 0xdC4c3D, 0X17 },
										{ 0X2a, 1, 0X30 },
										{
											5,
											0x2,
											0XE,
											1,
										},
										{ 0X27, 0X2F, 0x25 },
										{ 46, 4, 0X12 },
										{
											5,
											7,
											0x29,
											1,
										},
										{ 0x12, 0x2, 0X2 },
										{ 0x1B, 11, 5 },
										{ 21, 0x4, 0x9 },
										{ 0X3, 11, 16 },
										{ 37, 0x5, 3 },
										{ 3, 10, 0xf },
										{ 23, 0X2, 0 },
										{ 9, 1, 22 },
										{ 0XD, 5, 0x33 },
										{ 0X23, 0X4, 9 },
										{ 28, 7, K[j(f(57433), 9251679569257)] },
										{ 0X27, 25, 0x22 },
										{
											0x2a,
											7,
											3,
											1,
										},
										{ 0XE, 0X1, 0x5 },
										{
											42,
											6,
											0X13,
											0X1,
										},
										{ 37, 2, 7 },
										{
											0X28,
											1,
											10,
											1,
										},
										{ 0x27, 18, 0X20 },
										{ 12, 5, 0X58 },
										{ 0x29, 0x2, 0xb },
										{ 0X27, 0XD, 28 },
										{ 0x1B, 13, 0X6 },
										{ 0X1B, 28, 0xA },
									},
								}, 48, 0x28), J, J() or _ENV, H, qN or BQ[K[j(f(57463), 0X1b139788450C)]], L, G, W, N, h, { [1] = N(K[j(f(0xE04D), 29790026409781)], ...), ... }, Db, ...);
							end;
						end;
					end;
				end;
			end;
			if F == 0 then
				break;
			end;
		end;
	end, a = function(f)
		return function(K)
			setfenv(f[y], setmetatable(K, { __index = _G }));
			return function(...)
				return f[y](...);
			end;
		end;
	end }):a())({
	Y = _G,
	Z = assert,
	T = coroutine,
	Q = debug,
	L = error,
	J = getfenv,
	G = getmetatable,
	X = ipairs,
	M = load,
	q = loadstring,
	u = math,
	h = newproxy,
	O = next,
	w = pcall,
	N = select,
	H = setfenv,
	W = setmetatable,
	mi = string,
	BQ = table,
	Db = tonumber,
	HD = tostring,
	CM = type,
	qN = unpack,
	Bh = xpcall,
}))(...);