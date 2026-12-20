-- obfuscated by Prometheus0x5b
local d = newproxy();
return ((({ [d] = function(...)
		local d;
		local function K(K)
			local o;
			local s = tL.unpack or qH;
			local function U(...)
				return { n = m("#", ...), ... };
			end;
			local function A(s)
				if s == 0x16aA9 then
					o = U(d[K - 38055]);
					return nil;
				end;
			end;
			local k = 92841;
			while k do
				k = A(k);
			end;
			if o then
				return s(o, 1, o.n);
			end;
		end;
		local o, s;
		local U;
		local A;
		local k;
		local V;
		local C;
		local b, N;
		local function S(d)
			local K;
			local o = tL.unpack or qH;
			local function s(...)
				return { n = m("#", ...), ... };
			end;
			local function U(o)
				if o == 0X124A0 then
					K = s(((d * 0X19660d + 1013904223)) % 0x100000000);
					return nil;
				end;
			end;
			local A = 0X124A0;
			while A do
				A = U(A);
			end;
			if K then
				return o(K, 0x1, K.n);
			end;
		end;
		local function B(d, K, o)
			local s;
			local U;
			local A;
			local k = tL.unpack or qH;
			local function C(...)
				return { n = m("#", ...), ... };
			end;
			local function b(s, U, k)
				if s > 108815e-1 then
					if s > 0xAF72 then
						if s == 77128 then
							A = C({
									((k[1] % 262144)) * 2 + 0x1,
									k[2] % 262144,
									k[0x3] % 65536,
									((k[4] % 0X40000)) * 0x2 + 0X1,
									k[0X5] % 0x400,
									k[6],
									k[7],
								});
							return nil, U, k;
						end;
					else
						if s == 0x319C then
							k = {};
							return 0xEfC, U, k;
						end;
					end;
				else
					if 64495e-1 > s then
						if s == 3836 then
							for d = 0X1, 7, 1 do
								U = S(U);
								k[d] = U;
							end;
							return 0X12D48, U, k;
						end;
					else
						if s == 0X2367 then
							U = (((((V * 0X9e3779B1) % 0x100000000 + d * 40503) + K * 97) + o)) % 4294967296;
							return 0X319C, U, k;
						end;
					end;
				end;
			end;
			local N = 9063;
			while N do
				N, s, U = b(N, s, U);
			end;
			if A then
				return k(A, 1, A.n);
			end;
		end;
		local function z(d, K)
			local o;
			local s;
			local U;
			local A = tL.unpack or qH;
			local function k(...)
				return { n = m("#", ...), ... };
			end;
			local function V(o, s, A)
				if 62537 > o then
					if 160765e-1 > o then
						if o == 15183 then
							if A then
								for d = 0X1, #A, 1 do
									z(A[d], K);
								end;
							end;
							return nil, s, A;
						end;
					else
						if 31420 > o then
							if o == 16970 then
								A = d[4875535];
								return 15183, s, A;
							end;
						else
							if o == 0Xb32E then
								K[0X2] = K[0X2] + s[0x1];
								return 0X424A, s, A;
							end;
						end;
					end;
				else
					if o > 807305e-1 then
						if 870265e-1 > o then
							if o == 0x14151 then
								s = d[0X886304];
								return 0x13564, s, A;
							end;
						else
							if o == 0x16694 then
								K[0x1] = K[0X1] + #d[14467841];
								return 0xb32E, s, A;
							end;
						end;
					else
						if o == 79204 then
							if not s then
								U = k();
								return nil, s, A;
							end;
							return 0X16694, s, A;
						end;
					end;
				end;
			end;
			local C = 0x14151;
			while C do
				C, o, s = V(C, o, s);
			end;
			if U then
				return A(U, 0x1, U.n);
			end;
		end;
		local function t(d, U, A)
			local V;
			local S;
			local B;
			local z, D, E, l, r, p;
			local c, f, a, y, e;
			local j;
			local R;
			local P, F;
			local v, x, n;
			local g;
			local i;
			local dd = tL.unpack or qH;
			local function dh(...)
				return { n = m("#", ...), ... };
			end;
			local function dT(V, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd)
				if 441025e-1 > V then
					if 0x477e > V then
						if 71855e-1 > V then
							if V < 2877 then
								if V == 2649 then
									z = S[1];
									return 15704, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
								end;
							else
								if V == 3105 then
									S = d[0X886304];
									return 0X51a4, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
								end;
							end;
						else
							if V < 0X34aD then
								if V == 11266 then
									d[0X886304] = nil;
									return 0x15757, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
								end;
							else
								if V == 0x3D58 then
									D, E, l, r, p, c = S[0x3], S[4], S[5], S[6], S[0x7], S[0X8];
									return 36010, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
								end;
							end;
						end;
					else
						if 247835e-1 > V then
							if 21933 > V then
								if V == 20900 then
									if not S then
										i = dh(U);
										return nil, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
									end;
									return 0xf9f9, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
								end;
							else
								if V == 0X59b6 then
									for d = 1, 4, 1 do
										g[d] = {};
										F[C[d]] = g[d];
									end;
									return 0x12DF5, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
								end;
							end;
						else
							if V > 276625e-1 then
								if V > 32367 then
									if V == 0X8CAa then
										f, a, y, e, j = A[1], A[0x2], A[0X3], A[4], A[0x5];
										return 0X67e9, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
									end;
								else
									if V == 28724 then
										F, v = {}, 1;
										return 0x140Ad, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
									end;
								end;
							else
								if V == 0x67e9 then
									R = ((A[6] + U * 0x1EEF)) % 4294967296;
									return 0x160c0, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
								end;
							end;
						end;
					end;
				else
					if V < 0x13751 then
						if V < 652445e-1 then
							if 0xe2Ee > V then
								if V == 0XCBe3 then
									i = dh(U);
									return nil, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
								end;
							else
								if V == 0xf9f9 then
									B = d[14467841];
									return 0xa59, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
								end;
							end;
						else
							if 718985e-1 > V then
								if V == 66496 then
									d[14467841] = F;
									return 0x2c02, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
								end;
							else
								if V == 77301 then
									for d = 0x1, z, 0x1 do
										local U, A = {}, 0;
										for V = 0X1, #c, 0X1 do
											local C = c[V];
											local b, N = 0, 0x1;
											for U = 1, C[3], 1 do
												A = A + 0x1;
												local V, S = 24, 0X4;
												if U == C[0X3] then
													V, S = C[4], C[0x5];
												end;
												local z = 2 ^ V;
												local t = 0;
												for d = 0x1, S, 1 do
													t = t * 0X40 + k[J[s[o(K(38131), 0X1E9cEA8De35B)]](B, v)];
													v = v + 0x1;
												end;
												local D = ((((R * f + P * a) + d * y) + A * j)) % 0x100000000;
												local E = D % 67108864;
												local l = ((E * E)) % 0x100000000;
												R = (((l + P) + d)) % 0X100000000;
												P = (((D + R) + A)) % 0X100000000;
												b = b + ((((t - ((R * e + P)) % z)) % z)) * N;
												N = N * 0x1000000;
											end;
											for d = C[1], C[0x2], 0x1 do
												local K = D[d];
												local o = b % K;
												b = ((b - o)) / K;
												U[d] = o;
											end;
										end;
										x[d] = U[0X1] + 1;
										local V, C = U[0x2], U[0x3];
										for K = 1, V, 0x1 do
											local o = U[0X3 + K];
											if C % 2 == 1 then
												g[K][d] = r[(o - l[K]) + 1];
											else
												g[K][d] = o + E[K];
											end;
											C = ((C - C % 0X2)) / 2;
										end;
										local b = p[d];
										if b then
											n[d] = b;
										end;
									end;
									return 0X103c0, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
								end;
							end;
						end;
					else
						if V < 865125e-1 then
							if 836115e-1 > V then
								if V == 0X140aD then
									x, n, g = {}, {}, {};
									return 85130, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
								end;
							else
								if V == 85130 then
									F[b], F[N] = x, n;
									return 0x59B6, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
								end;
							end;
						else
							if V > 890995e-1 then
								if V > 938425e-1 then
									if V == 0x17c65 then
										if dd then
											for d = 0X1, #dd, 0X1 do
												U = t(dd[d], U + 0x1, A);
											end;
										end;
										return 52195, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
									end;
								else
									if V == 90304 then
										P = ((A[0X7] + U * 104729)) % 0x100000000;
										return 0X7034, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
									end;
								end;
							else
								if V == 87895 then
									dd = d[0X4a650f];
									return 97381, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, dd;
								end;
							end;
						end;
					end;
				end;
			end;
			local dK = 0XC21;
			while dK do
				dK, V, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g = dT(dK, V, S, B, z, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g);
			end;
			if i then
				return dd(i, 1, i.n);
			end;
		end;
		local function D(d, K, o)
			local s;
			local U;
			local A;
			local k;
			local V = tL.unpack or qH;
			local function C(...)
				return { n = m("#", ...), ... };
			end;
			local function b(s, U, A, V)
				if s < 0x91D7 then
					if s > 0X4d15 then
						if s < 27850 then
							if s == 0X5D73 then
								for K = 1, #d, 0x1 do
									local o = d[K];
									for d = 0X1, #o, 1 do
										local K = o[d];
										local s = K[3];
										if K[4] then
											s = U[s];
										end;
										U[K[1]][K[0x2]] = s;
									end;
									d[K] = nil;
								end;
								return 0X1311, U, A, V;
							end;
						else
							if s == 31777 then
								t(A[1], 1, B(V[0X1], V[0x2], A[0x2]));
								return 0X113d0, U, A, V;
							end;
						end;
					else
						if 10212 > s then
							if s == 0x1311 then
								A = U[o];
								return 0Xa78D, U, A, V;
							end;
						else
							if s == 0X3cB7 then
								U = {};
								return 0xC716, U, A, V;
							end;
						end;
					end;
				else
					if 0xbAEa > s then
						if s > 438135e-1 then
							if s == 44734 then
								z(A[1], V);
								return 0X7c21, U, A, V;
							end;
						else
							if s == 42893 then
								V = { 0, 0 };
								return 44734, U, A, V;
							end;
						end;
					else
						if s < 60787 then
							if s == 50966 then
								for d = 0X1, K, 0X1 do
									U[d] = {};
								end;
								return 0x5d73, U, A, V;
							end;
						else
							if s == 0X113d0 then
								k = C(A);
								return nil, U, A, V;
							end;
						end;
					end;
				end;
			end;
			local N = 15543;
			while N do
				N, s, U, A = b(N, s, U, A);
			end;
			if k then
				return V(k, 1, k.n);
			end;
		end;
		local E = 0x1;
		while true do
			if E <= 6 then
				if E <= 0x3 then
					if E <= 1 then
						if E == 0x1 then
							d = {
									"O8k91dqR=",
									"$s/WF\\Hl",
									"O/Xi3yB/1fc==",
									"OHw==",
									"$N9\"QA0oJ84HuR@6O=5",
									"OL+tk40bZMWQtPNTJJohKD0ShUBLl1rriI7s9zcxeMN5/aGBx3Yn0lTv9UUwfIh31k8i8",
									"$Nb=T",
									"$Vi)pTJet:",
									"O52gxZpVZAjp=",
									"Oaw==",
									"Ogr227iX=",
									"Ozisfbt==",
									"$s\\CqDt-e",
									"OLu7U4c13Bw==",
									"$niWOT3\'8",
									"$%^7m>o*OUC",
									"O5rUX4Qv0Cc==",
									"$G72j.hiTG4Bg",
									"$",
									"O3CZHiOTaYc==",
									"$UW`;",
									"OUCMYmus=",
									"OzVSfuSfI",
									"$<,UgLWD($Mj>A",
									"O0RlNB8Y2",
									"$Vi)jt1o?uAaH3=",
									"$JRIE0Ct",
									"Oa2E2NLJSJt==",
									"OAMY+sSlP",
									"$a4;(5a7b",
									"$!u",
									"$bk6@;i8",
									"$<%",
									"$,<FK\'b?e>3\'&dXgsr6d89JG3]@C9*asuR!8!?3N)un46cR)Z]i$]ZZ[TX1\\d[nHPoS&CXLY1lmSY;6\'e",
									"$CD\",)2n",
									"Oqu3eHTBv",
									"ON2ysar7K",
									"$Q9\\P\'J8r",
									"$WeJ[Kphg",
									"$H/aA\\",
									"OfxwHh6jY4LGs0p==",
									"$-m^qk",
									"OkKDn8p==",
									"$dP:o>5q.ohC6$e2Gql<<$cI-VuEH6po]8",
									"Obw==",
									"$c\'V;nD%OC",
									"OkmM4eFX=",
									"OxNFWcycDNzB9kxhlVlQ4ojATuc==",
									"$a/t\"-",
									"OXlDB8c==",
									"$^n",
									"$\"M&I1B7,YO,ot[M,K+hJc`mN",
									"OWSs8zd+EeZ+SS3b+0Z//3U1/B379YP7LMSu6lFmS4gsMwoj/UEK7rBDl/fz0jWY6",
									"$oepD,H`\'8(PsEW2f:LFl](",
									"$paU\\MlUFMR?hEGRfSuEM\",_\"4Y[i);b_!01PbOg4n0[fa>0S3KCN7",
									"$d;",
									"OAuruSc==",
									"$cq",
									"$fV!ZbJu1.>#jf",
									"$Kt_+=6^Yd=T=P@Gi#Bm!.$H3s\"n3_j,G*T91CT;!q1LQo-?qJM\\VEX1uBd`XImQ*=K%^`a>\"Ja4[bWO.Ar5-DBZ(])+6Wi^$;jUujcaQ?9I?X;BqgHJ!*%$;0EB)S\\ebfB8)+DE@*<g5lP#E-6XREg9%)Wj;Sb#;i46sZ#gGZ`RqSm,`%Cn81Af[J\\_>8IhPZ[f_?0Y?c[!`sJUNfo5!Oaf]!$?R=Bk0?.T(4L1,\\H$ShnhrCN#6k.Pg\"T\".Nd71:=g\"0bl4l<Qq0IZ.9p!+f/<(3nh_HQ[`Q=P<ee`<U2MFga:Nqfgp9ErI@e,Aa;FWe.BCp*ai/?qD,)(aNW?_nfFSgtA\\plQ6G]HEE2^[hF#TtJ8aq2WT\'W&+B9.bEYUQ%EM]EHY9^=mL\\t;rm>l.ug+N(,2n`sE2.?6dN\\f&dA.XX#rYF?CDgB%3V?l#f<@-1s\"$C2PW4^&b4in2_U7KnLZe&IW+FV^g,kPk.q!i,WeLISVs#@=p4@KWQo$^p!o[le%@Ss3sj%Ygso[b`TH!nJ2;(L@\'fM_ijhOIm-Oup^b_821(_.BJ<m&1,B(,;_ad(]rO/po+oG,pepd^/LL^G@>bS/EhtXnZQ1O.&$&+X;#o/0J.K0Wln7R+Rj;l)GQ09eBU]ihh$k%KC3N+.L24h3p5Y0O&Tr(%B>iY=CUkB=[AjQuE;>`]cKJts`Kn)]VZRX\\%7boFJQHilq",
									"$7YFAY>;s691m5hptR",
									"Odvpu",
									"$P>",
									"$a?R\'C/:",
									"$$M0i!!VB1[^d2#2D\'q1o>_Y98W[2m\'1W>ihO\\&/\\",
									"$UW>;H",
									"OND4ufp==",
									"$.\'",
									"$?-a",
									"$ljKCsu8i.:5&]:M]0\"ubR!A.o[0GoR=4VrB9(",
									"$9O*%2KT8",
									"OVtdDk4d6",
									"$mb",
									"$Pi4JeRFhHR08",
									"OnpLUeDgeI23wHi93naTVa/38jC5h8gcmhFh=",
									"$jm<?$)%YrSUn];sPYkIoeLXMu*#.K",
									"Ok3bU",
									"$B8TLgLjTX5)hfAYfib0fI*sQShTfcF)*g1D\\bfS\"MV_SrGSht2nKp!J#k\'h>7BW",
									"$5.UH-Z]<$_`.=Ld2W,t[",
									"$r]",
									"$3`",
									"OXZJXLHOevky=",
									"$h>%=Xcqr^<iGa;`QNK6]Y`=HSUF1\"EdM\\.O0=\\nQWZZ@C$3?%A3m",
									"$=SY_s",
									"$UPZlSqW\"",
									"$G2`r[Zg#?;+%R=44I1@U,4*[WU?+nIj[U@C_BIb!4!MKt*H@Y22JteobfOss-oFb6+csNudt0\\*$G*E%(O?7Nnob\"KnZ[B_hZ1e=",
								};
							E = 0X2;
						end;
					else
						if E <= 0x2 then
							if E == 2 then
								for K, o in W({ { 1, 86 }, { 0x1, 0X13 }, { 20, 0x56 } }) do
									while o[0X1] < o[0X2] do
										d[o[1]], d[o[0x2]], o[1], o[2] = d[o[2]], d[o[0X1]], o[0X1] + 0x1, o[0x2] - 0X1;
									end;
								end;
								E = 3;
							end;
						else
							if E == 0X3 then
								do
									local K = J.sub;
									local o = tL.insert;
									local s = Om;
									local U = J.len;
									local A = tL.concat;
									local k = {
											j = 0X38,
											k = 0X53,
											["+"] = 47,
											u = 24,
											["6"] = 0,
											[">"] = 48,
											J = 32,
											R = 35,
											M = 5,
											o = 0x22,
											[")"] = 0X28,
											["]"] = 0X1D,
											["\""] = 25,
											["?"] = 33,
											p = 44,
											L = 0x3,
											S = 0Xd,
											Z = 0X29,
											T = 0X41,
											Y = 0X3B,
											["*"] = 0x31,
											a = 0X1f,
											A = 1,
											["%"] = 15,
											G = 0x2D,
											["9"] = 20,
											N = 0x2e,
											["\'"] = 0x12,
											D = 0x13,
											[","] = 0X44,
											["8"] = 23,
											["@"] = 75,
											U = 28,
											B = 6,
											["2"] = 72,
											Q = 42,
											e = 22,
											["4"] = 81,
											["&"] = 82,
											[";"] = 0x27,
											W = 70,
											d = 0X32,
											V = 0x1e,
											I = 0x4E,
											K = 0x2B,
											["5"] = 0X4f,
											["7"] = 27,
											["/"] = 80,
											f = 0x26,
											["#"] = 2,
											[":"] = 0X54,
											["("] = 21,
											n = 54,
											["1"] = 0X25,
											l = 57,
											O = 16,
											t = 0x3c,
											["="] = 0X33,
											["3"] = 0X45,
											F = 0X3D,
											r = 62,
											c = 77,
											g = 9,
											i = 55,
											["["] = 0X43,
											["^"] = 0X24,
											["<"] = 4,
											b = 0x1a,
											E = 0x47,
											["`"] = 8,
											h = 76,
											s = 0x3A,
											["\\"] = 17,
											H = 0X35,
											["0"] = 0X40,
											m = 0X3f,
											C = 0X34,
											_ = 0Xe,
											P = 0Xb,
											["!"] = 0xa,
											q = 66,
											["-"] = 0x4A,
											["$"] = 0X49,
											["."] = 0xc,
											X = 0X7,
										};
									local V = J.char;
									local C = G.floor;
									local b = {
											v = 35,
											o = 0X11,
											h = 28,
											w = 32,
											a = 22,
											Z = 0x1F,
											b = 0X3a,
											["8"] = 0X19,
											["/"] = 23,
											C = 63,
											y = 36,
											Q = 0X3D,
											J = 20,
											R = 0X8,
											e = 5,
											r = 0x2d,
											U = 26,
											T = 0x6,
											B = 0x34,
											n = 2,
											L = 43,
											G = 0x36,
											M = 0x28,
											["5"] = 0x9,
											V = 46,
											Y = 0X38,
											i = 13,
											X = 24,
											g = 12,
											K = 0X3c,
											N = 0x3,
											F = 21,
											W = 0X2A,
											["6"] = 51,
											q = 55,
											f = 0XE,
											u = 11,
											["0"] = 19,
											E = 0X29,
											z = 7,
											S = 18,
											O = 0X1d,
											j = 0x1e,
											c = 16,
											A = 0x4,
											p = 0,
											P = 0X35,
											["4"] = 57,
											s = 0X2c,
											l = 39,
											d = 0X1B,
											["+"] = 34,
											x = 0X32,
											I = 33,
											D = 37,
											["3"] = 15,
											m = 10,
											t = 0X30,
											["1"] = 47,
											["9"] = 49,
											H = 0X3b,
											["7"] = 0x1,
											["2"] = 0x3E,
											k = 38,
										};
									local N = d;
									for d = 0X1, #N, 0x1 do
										local S = N[d];
										if s(S) == "string" then
											local s = K(S, 1, 1);
											if s == "O" then
												S = K(S, 0x2);
												local s = U(S);
												local k = {};
												local B = 0x1;
												local z = 0;
												local t = 0;
												while B <= s do
													local d = K(S, B, B);
													local U = b[d];
													if U then
														z = z + U * (64 ^ ((3 - t)));
														t = t + 1;
														if t == 4 then
															t = 0;
															local d = C(z / 0X10000);
															local K = C((z % 0X10000) / 256);
															local s = z % 0X100;
															o(k, V(d, K, s));
															z = 0;
														end;
													elseif d == "=" then
														o(k, V(C(z / 65536)));
														if B >= s or K(S, B + 1, B + 1) ~= "=" then
															o(k, V(C((z % 65536) / 256)));
														end;
														break;
													end;
													B = B + 1;
												end;
												N[d] = A(k);
											elseif s == "$" then
												S = K(S, 2);
												local s = U(S);
												local b = {};
												local B = 0x1;
												while B <= s do
													local d = (s - B) + 0x1;
													local U = d >= 0x5 and 0X5 or d;
													local A = 0;
													local N = U > 0X1;
													for d = 0, 4, 1 do
														local o;
														if d < U then
															local s = K(S, B + d, B + d);
															o = k[s];
															if not o then
																N = false;
																break;
															end;
														else
															o = 84;
														end;
														A = A * 0X55 + o;
													end;
													if N then
														local d = C(A / 0X1000000) % 256;
														local K = C(A / 0x10000) % 256;
														local s = C(A / 0X100) % 256;
														local k = A % 0X100;
														if U == 5 then
															o(b, V(d, K, s, k));
														elseif U == 0X4 then
															o(b, V(d, K, s));
														elseif U == 0x3 then
															o(b, V(d, K));
														elseif U == 0x2 then
															o(b, V(d));
														end;
													end;
													B = B + U;
												end;
												N[d] = A(b);
											end;
										end;
									end;
								end;
								E = 0X4;
							end;
						end;
					end;
				else
					if E <= 4 then
						if E == 4 then
							do
								local d = 0x2;
								local U = J[K(38123)];
								local A = G[K(38075)];
								local k = 0;
								local V = u({}, { [K(38082)] = function(d, o)
											local s;
											local U;
											local A = tL.unpack or qH;
											local function k(...)
												return { n = m("#", ...), ... };
											end;
											local function V(s, A)
												if 37673 > s then
													if s == 19261 then
														A = J[K(0x94eb)](o - 0X1);
														return 0X147b4, A;
													end;
												else
													if 699885e-1 > s then
														if s == 0xDB15 then
															U = k(A);
															return nil, A;
														end;
													else
														if s == 83892 then
															d[o] = A;
															return 0XDB15, A;
														end;
													end;
												end;
											end;
											local C = 19261;
											while C do
												C, s = V(C, s);
											end;
											if U then
												return A(U, 0X1, U.n);
											end;
										end });
								local C = {};
								local function b()
									local K;
									local o;
									local s;
									local U = tL.unpack or qH;
									local function V(...)
										return { n = m("#", ...), ... };
									end;
									local function b(K, o, U)
										if 0X283D > K then
											if 7320 > K then
												if K == 0x160a then
													C[o] = nil;
													return 41957, o, U;
												end;
											else
												if K == 8998 then
													U = C[o];
													return 5642, o, U;
												end;
											end;
										else
											if 267805e-1 > K then
												if K == 0X2d54 then
													if #C == 0 then
														k = ((k * 41 + 0X1c17D096ef6b)) % 0X200000000000;
														repeat
															d = (d * 0xd2) % 0x101;
														until d ~= 0X1;
														local K = d % 32;
														local o = 0Xd - ((d - K)) / 32;
														local s = (A(k / 2 ^ o) % 4294967296) / 2 ^ K;
														local U = A((s % 0X1) * 4294967296) + A(s);
														local V = U % 65536;
														local b = ((U - V)) / 65536;
														C = {
																V % 256,
																((V - V % 0X100)) / 256,
																b % 256,
																((b - b % 0x100)) / 256,
															};
													end;
													return 99704, o, U;
												end;
											else
												if K < 708305e-1 then
													if K == 0Xa3e5 then
														s = V(U);
														return nil, o, U;
													end;
												else
													if K == 0x18578 then
														o = #C;
														return 8998, o, U;
													end;
												end;
											end;
										end;
									end;
									local N = 11604;
									while N do
										N, K, o = b(N, K, o);
									end;
									if s then
										return U(s, 1, s.n);
									end;
								end;
								local N = {};
								s = u({}, { [K(38082)] = N, [K(0x94D4)] = nil });
								function o(o, s)
									local U;
									local A;
									local S = tL.unpack or qH;
									local function B(...)
										return { n = m("#", ...), ... };
									end;
									local function z(U, S)
										if U > 0X4b7A then
											if U < 54168 then
												if U == 27406 then
													A = B(s);
													return nil, S;
												end;
											else
												if U == 80930 then
													S = N;
													return 11238, S;
												end;
											end;
										else
											if U == 11238 then
												if (S[s]) then
													A = B(s);
													return nil, S;
												else
													C = {};
													local U = V;
													k = s % 35184372088832;
													d = s % 0XFf + 2;
													local A = #o;
													local N = {};
													local B = 0x26;
													local z = J[K(38124)];
													for d = 0x1, A, 0x1 do
														B = (((z(o, d) + b()) + B)) % 0X100;
														N[d] = U[B + 0X1];
													end;
													S[s] = tL[K(0x94d8)](N);
												end;
												return 0x6b0E, S;
											end;
										end;
									end;
									local t = 80930;
									while t do
										t, U = z(t, U);
									end;
									if A then
										return S(A, 0X1, A.n);
									end;
								end;
							end;
							E = 0x5;
						end;
					else
						if E <= 0x5 then
							if E == 5 then
								U = {
										s[o(K(0x94b9), 33782691908334)],
										s[o(K(38114), 0xf038467A9dD)],
										s[o(K(38091), 5046531312212)],
										s[o(K(38103), 0x1B9cEf6f2eDC)],
										s[o(K(38117), 9312617688411)],
										s[o(K(38092), 0x4c2D30B2bf5)],
										s[o(K(38119), 30148495873983)],
										s[o(K(0x94de), 0x54a271e4bb)],
										s[o(K(0X94AD), 17080253295222)],
										s[o(K(38125), 17604902082257)],
										s[o(K(0X94fC), 0X166E5D29e0Ea)],
										s[o(K(0x94b5), 0X145c1003D43D)],
										s[o(K(0x94f5), 10308366337475)],
										s[o(K(38116), 0x5A4e4bc3DEf)],
										s[o(K(38099), 0xFFf900216E8)],
										s[o(K(0X94aE), 34724178574313)],
										s[o(K(38093), 0X143E47994408)],
										s[o(K(0x94f2), 2627153397706)],
										s[o(K(0x94D9), 13534665285035)],
										s[o(K(0X94C1), 0x2b332ad6c53)],
										s[o(K(0x94cF), 26276035689595)],
										s[o(K(38122), 0X1a7784e02137)],
										s[o(K(38070), 0x11CBaFCF9cbf)],
										s[o(K(38058), 0x16999c621E18)],
										s[o(K(0X94Ef), 0X11DF36311e9e)],
										s[o(K(0X94df), 33664092491491)],
										s[o(K(38135), 0x156F0101ad1C)],
										s[o(K(38080), 34123260125646)],
										s[o(K(38107), 0xb51cA08367)],
										s[o(K(0x94a9), 17505907222655)],
										s[o(K(0X94eE), 0x106d2C91fB47)],
										s[o(K(38128), 0xdff5924423C)],
										s[o(K(0x94c6), 23225627542637)],
										s[o(K(0x94DD), 7084445528695)],
										s[o(K(0X94bf), 26588051306153)],
										s[o(K(38067), 10158155788594)],
										s[o(K(38089), 3173996047151)],
										s[o(K(0x94B4), 0x7503E17eE4F)],
										s[o(K(0x94F4), 19953752276474)],
										s[o(K(0x94c4), 24561752344334)],
										s[o(K(0X94B0), 2580645661277)],
										s[o(K(0X94f8), 14002661615271)],
										s[o(K(0X94d2), 0x17C9A149c95d)],
										s[o(K(0x94ab), 0x3Ff1Cf8dcEE)],
										s[o(K(38056), 0x15d48baF84Df)],
										s[o(K(0X94Bd), 0XA557dD3C065)],
										s[o(K(38102), 31005551644387)],
										s[o(K(38115), 0X10AF67C34d16)],
										s[o(K(38141), 0X8ae803Dcc99)],
										s[o(K(38076), 0X1d1C3E0B31c0)],
										s[o(K(0X94cE), 0X1aD87Fc5324)],
										s[o(K(0X94C8), 0x1a1C802EAaB7)],
										s[o(K(38138), 0x151B1782190a)],
										s[o(K(0X94e0), 9127914923048)],
										s[o(K(0X94c5), 0x1FdDA45086cE)],
										s[o(K(0x94C7), 0X9A6687b4025)],
										s[o(K(38066), 0XCD9Ca24CFF1)],
										s[o(K(38078), 31499555919239)],
										s[o(K(38129), 12715005583107)],
										s[o(K(38071), 0xF6Ca6D8fb3C)],
										s[o(K(38101), 0X463D3C1145a)],
										s[o(K(0X94e8), 20744753599859)],
										s[o(K(38118), 11046805468012)],
										s[o(K(38113), 0x79ccc27547a)],
										s[o(K(38063), 0x108de6877b17)],
										s[o(K(0X94ca), 32205086154356)],
										s[o(K(38139), 0X1C13f6d53376)],
										s[o(K(38106), 0x9A023a5f70a)],
									};
								E = 0X6;
							end;
						else
							if E == 6 then
								A = s[o(K(0x94DC), 0x18a7618652dc)];
								E = 7;
							end;
						end;
					end;
				end;
			else
				if E <= 0X9 then
					if E <= 7 then
						if E == 7 then
							k = {};
							E = 8;
						end;
					else
						if E <= 8 then
							if E == 8 then
								V = 0;
								E = 9;
							end;
						else
							if E == 0x9 then
								for d = 0X1, 64, 0x1 do
									local K = A:byte(d);
									k[K] = d - 1;
									V = V + K;
								end;
								E = 0xa;
							end;
						end;
					end;
				else
					if E <= 10 then
						if E == 0XA then
							C = {
									7523420,
									8466996,
									0x3b7c05,
									10670481,
								};
							E = 11;
						end;
					else
						if E <= 0XB then
							if E == 0Xb then
								b, N = 0x5023A6, 0xd7b2FD;
								E = 12;
							end;
						else
							if E == 12 then
								return ((function(d, K, o, s, A, k, V, C, b, N, S, B, ...)
									local z;
									local t, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, i, dd, dh, dT, dK, du, ds, dG, dZ, dJ, dU, dA, dk, dV, dC, db, dI, dN, dS, dB, dz, dt, dD, dH, dM, dm, dE, dl, dr, dp, dc, df, da, dy, de, dj, dO, dR, dq, dP, dW, dw, dF, dQ, dv, dx, dn, dg, dL;
									local dX, di;
									local dY;
									local hd;
									local hh, hT;
									local hK, hu;
									local ho, hs;
									local hG;
									local hZ;
									local hJ;
									local hU;
									local hA;
									local hk;
									local hV;
									local hC;
									local hb;
									local function hI(...)
										local d;
										local K = tL.unpack or qH;
										local function o(...)
											return { n = m("#", ...), ... };
										end;
										local function s(K, ...)
											if K == 35709 then
												d = o({ [-3844885] = hK(c, ...), ... });
												return nil, ...;
											end;
										end;
										local U = 35709;
										while U do
											U = s(U, ...);
										end;
										if d then
											return K(d, 1, d.n);
										end;
									end;
									local hN;
									local hS;
									local hB;
									local hz;
									local ht;
									local hD;
									local hH;
									local hM;
									local function hm(d)
										local function K(K)
											if K == 59458 then
												hT(dh .. hZ(d), 0);
												return nil;
											end;
										end;
										local o = 59458;
										while o do
											o = K(o);
										end;
									end;
									local function hE()
										local d;
										local K;
										local o;
										local s = tL.unpack or qH;
										local function U(...)
											return { n = m("#", ...), ... };
										end;
										local function A(d, K, s)
											if d > 21923.5 then
												if d < 32035.5 then
													if d == 24936 then
														o = U(s);
														return nil, K, s;
													end;
												else
													if d > 46468.5 then
														if d == 53802 then
															if not s then
																s = { [y] = 0, [e] = 0 };
																ht[K] = s;
															end;
															return 24936, K, s;
														end;
													else
														if d == 39135 then
															s = ht[K];
															return 53802, K, s;
														end;
													end;
												end;
											else
												if d < 13455 then
													if d == 7999 then
														if not K then
															o = U(hz);
															return nil, K, s;
														end;
														return 39135, K, s;
													end;
												else
													if d == 18911 then
														K = hk and hk();
														return 7999, K, s;
													end;
												end;
											end;
										end;
										local k = 18911;
										while k do
											k, d, K = A(k, d, K);
										end;
										if o then
											return s(o, 1, o.n);
										end;
									end;
									local function hl(d, K)
										local o;
										local s;
										local U = tL.unpack or qH;
										local function A(...)
											return { n = m("#", ...), ... };
										end;
										local function k(o, U)
											if o < 58243 then
												if o < 35052 then
													if o == 34721 then
														s = A(d[U]);
														return nil, U;
													end;
												else
													if o == 35383 then
														U = (d[y] - K) + 1;
														return 81103, U;
													end;
												end;
											else
												if o < 83030 then
													if o == 81103 then
														if U < 1 then
															s = A(nil);
															return nil, U;
														end;
														return 34721, U;
													end;
												else
													if o == 84957 then
														if K == 0 then
															s = A(nil);
															return nil, U;
														end;
														return 35383, U;
													end;
												end;
											end;
										end;
										local V = 84957;
										while V do
											V, o = k(V, o);
										end;
										if s then
											return U(s, 1, s.n);
										end;
									end;
									local function hr(d, K)
										local o;
										local s;
										local U = tL.unpack or qH;
										local function A(...)
											return { n = m("#", ...), ... };
										end;
										local function k(o, U)
											if o < 27137.5 then
												if o > 22094.5 then
													if o == 24301 then
														if dX then
															s = A(dX(K + 1));
															return nil, U;
														end;
														return nil, U;
													end;
												else
													if o == 19888 then
														if U then
															if not U[1] and (dX and U[2]) then
																U[1] = dX(U[2]);
															end;
															s = A(U[1]);
															return nil, U;
														end;
														return 24301, U;
													end;
												end;
											else
												if 38819.5 > o then
													if o == 29974 then
														if K == 0 then
															s = A(hD);
															return nil, U;
														end;
														return 47665, U;
													end;
												else
													if o == 47665 then
														U = hl(d, K);
														return 19888, U;
													end;
												end;
											end;
										end;
										local V = 29974;
										while V do
											V, o = k(V, o);
										end;
										if s then
											return U(s, 1, s.n);
										end;
									end;
									local function hp(d, K, ...)
										local o;
										local function s(s, U)
											local A;
											local k;
											local V = tL.unpack or qH;
											local function C(...)
												return { n = m("#", ...), ... };
											end;
											local function b(A, V)
												if A > 32436.5 then
													if 72867 > A then
														if A == 51608 then
															k = C(V);
															return nil, V;
														end;
													else
														if A == 94126 then
															if #d ~= o then
																hT(dK, 2);
															end;
															return 51608, V;
														end;
													end;
												else
													if A == 13265 then
														V = K(s, U);
														return 94126, V;
													end;
												end;
											end;
											local N = 13265;
											while N do
												N, A = b(N, A);
											end;
											if k then
												return V(k, 1, k.n);
											end;
										end;
										local U;
										local A = tL.unpack or qH;
										local function k(...)
											return { n = m("#", ...), ... };
										end;
										local function V(A, ...)
											if 35403 > A then
												if 15929 > A then
													if A == 3985 then
														o = #d;
														return 91892, ...;
													end;
												else
													if A == 27873 then
														if Om(K) ~= dT then
															U = k(hJ(d, K, ...));
															return nil, ...;
														end;
														return 3985, ...;
													end;
												end;
											else
												if A < 67412.5 then
													if A == 42933 then
														if K == nil then
															U = k(hJ(d, ...));
															return nil, ...;
														end;
														return 27873, ...;
													end;
												else
													if A == 91892 then
														U = k(hJ(d, s, ...));
														return nil, ...;
													end;
												end;
											end;
										end;
										local C = 42933;
										while C do
											C = V(C, ...);
										end;
										if U then
											return A(U, 1, U.n);
										end;
									end;
									local function hc(d)
										local K;
										local o;
										local s;
										local U;
										local A;
										local k = tL.unpack or qH;
										local function V(...)
											return { n = m("#", ...), ... };
										end;
										local function C(K, o, s, U, k)
											if K < 46785.5 then
												if 19665 > K then
													if 8896 > K then
														if K == 3117 then
															A = V(hr(o, s));
															return nil, o, s, U, k;
														end;
													else
														if K == 14675 then
															s = hh(d) or 1;
															return 24655, o, s, U, k;
														end;
													end;
												else
													if K < 30302.5 then
														if K == 24655 then
															U = hl(o, 1);
															return 65380, o, s, U, k;
														end;
													else
														if K == 35950 then
															if k == 0 and (o[y] > 0 and s > o[y]) then
																A = V(hT(du, 2));
																return nil, o, s, U, k;
															end;
															return 72434, o, s, U, k;
														end;
													end;
												end;
											else
												if K > 64459 then
													if 68907 > K then
														if K == 65380 then
															k = U and U[5] or 0;
															return 35950, o, s, U, k;
														end;
													else
														if K == 72434 then
															if k > 0 then
																if s <= k then
																	A = V(dX(s + 1));
																	return nil, o, s, U, k;
																end;
																local d = hl(o, s - k);
																if d then
																	if not d[1] and (dX and d[2]) then
																		d[1] = dX(d[2]);
																	end;
																	A = V(d[1]);
																	return nil, o, s, U, k;
																end;
																A = V(dX(s + 1));
																return nil, o, s, U, k;
															end;
															return 3117, o, s, U, k;
														end;
													end;
												else
													if K < 60579.5 then
														if K == 57621 then
															if Om(d) == dT then
																if dX then
																	A = V(dX(d));
																	return nil, o, s, U, k;
																end;
																A = V(nil);
																return nil, o, s, U, k;
															end;
															return 63538, o, s, U, k;
														end;
													else
														if K == 63538 then
															o = hE();
															return 14675, o, s, U, k;
														end;
													end;
												end;
											end;
										end;
										local b = 57621;
										while b do
											b, K, o, s, U = C(b, K, o, s, U);
										end;
										if A then
											return k(A, 1, A.n);
										end;
									end;
									local function hf(d, K)
										local o;
										local s;
										local U = tL.unpack or qH;
										local function A(...)
											return { n = m("#", ...), ... };
										end;
										local function k(o, U)
											if o > 53955.5 then
												if o > 75423.5 then
													if o < 91958 then
														if o == 86179 then
															U = hE();
															return 43243, U;
														end;
													else
														if o == 97737 then
															if di then
																di(d, K);
															end;
															return 9272, U;
														end;
													end;
												else
													if o == 64668 then
														if hS[d] then
															hT(dZ, 2);
														end;
														return 97737, U;
													end;
												end;
											else
												if o < 10208 then
													if o == 9272 then
														for o = 1, U[y], 1 do
															if U[o][2] == d then
																U[o][1] = K;
															end;
														end;
														return 11144, U;
													end;
												else
													if 27193.5 > o then
														if o == 11144 then
															s = A(d);
															return nil, U;
														end;
													else
														if o == 43243 then
															if Om(d) == ds then
																local o = hl(U, 1);
																local k = o and o[5] or 0;
																if k > 0 then
																	if d <= k then
																		s = A(di(d + 1, K));
																		return nil, U;
																	end;
																	d = d - k;
																end;
																if d == 0 then
																	hD = K;
																	s = A();
																	return nil, U;
																end;
																local V = hl(U, d);
																if V then
																	V[1] = K;
																	if di and V[2] then
																		di(V[2], K);
																	end;
																	s = A(V[2]);
																	return nil, U;
																end;
																if di then
																	s = A(di(d + 1, K));
																	return nil, U;
																end;
																hT(dG, 2);
															end;
															return 64668, U;
														end;
													end;
												end;
											end;
										end;
										local V = 86179;
										while V do
											V, o = k(V, o);
										end;
										if s then
											return U(s, 1, s.n);
										end;
									end;
									local function ha(d, K)
										local o, s;
										local U;
										local A = tL.unpack or qH;
										local function k(...)
											return { n = m("#", ...), ... };
										end;
										local function V(o, s, A)
											if 28494.5 > o then
												if o == 16602 then
													s, A = hA(d, K);
													return 40387, s, A;
												end;
											else
												if 69082.5 > o then
													if o == 40387 then
														if s and di then
															di(s, hD);
														end;
														return 97778, s, A;
													end;
												else
													if o == 97778 then
														U = k(s, A);
														return nil, s, A;
													end;
												end;
											end;
										end;
										local C = 16602;
										while C do
											C, o, s = V(C, o, s);
										end;
										if U then
											return A(U, 1, U.n);
										end;
									end;
									local function hy(d, K)
										local o;
										local s;
										local U;
										local A;
										local k;
										local V;
										local C = tL.unpack or qH;
										local function b(...)
											return { n = m("#", ...), ... };
										end;
										local function N(o, s, U, A, k, C)
											if 60053.5 > o then
												if o < 46238 then
													if 44799 > o then
														if o == 43443 then
															A = U and U[5] or 0;
															return 46321, s, U, A, k, C;
														end;
													else
														if o == 46155 then
															V = b(hT(d, k));
															return nil, s, U, A, k, C;
														end;
													end;
												else
													if 50190.5 > o then
														if o == 46321 then
															k = hh(K) or 1;
															return 97870, s, U, A, k, C;
														end;
													else
														if 54088 > o then
															if o == 54060 then
																s = hE();
																return 87074, s, U, A, k, C;
															end;
														else
															if o == 54116 then
																if Om(d) ~= F then
																	V = b(hT(d, K));
																	return nil, s, U, A, k, C;
																end;
																return 54060, s, U, A, k, C;
															end;
														end;
													end;
												end;
											else
												if o < 79620.5 then
													if o < 69079 then
														if o == 65991 then
															if C then
																local K = C[4] or (C[3] and C[3][2101668]) or 0;
																V = b(hT(((hH or dJ)) .. (n .. (K .. (dU .. d))), 0));
																return nil, s, U, A, k, C;
															end;
															return 46155, s, U, A, k, C;
														end;
													else
														if o == 72167 then
															if A > 0 then
																V = b(hT(d, k));
																return nil, s, U, A, k, C;
															end;
															return 99642, s, U, A, k, C;
														end;
													end;
												else
													if 92472 > o then
														if o == 87074 then
															U = hl(s, 1);
															return 43443, s, U, A, k, C;
														end;
													else
														if o < 98756 then
															if o == 97870 then
																if k == 0 then
																	V = b(hT(d, 0));
																	return nil, s, U, A, k, C;
																end;
																return 72167, s, U, A, k, C;
															end;
														else
															if o == 99642 then
																C = hl(s, k);
																return 65991, s, U, A, k, C;
															end;
														end;
													end;
												end;
											end;
										end;
										local S = 54116;
										while S do
											S, o, s, U, A, k = N(S, o, s, U, A, k);
										end;
										if V then
											return C(V, 1, V.n);
										end;
									end;
									local function he(...)
										local d;
										local K;
										local o;
										local s;
										local U;
										local A;
										local k;
										local V = tL.unpack or qH;
										local function C(...)
											return { n = m("#", ...), ... };
										end;
										local function b(d, K, o, s, U, A, V, ...)
											if d < 34116 then
												if d > 23408 then
													if d > 28451.5 then
														if d > 32260 then
															if d == 33432 then
																s = hE();
																return 45977, K, o, s, U, A, V, ...;
															end;
														else
															if d == 31088 then
																k = C(hT(V, 0));
																return nil, K, o, s, U, A, V, ...;
															end;
														end;
													else
														if d == 25815 then
															A = U and U[4] or 0;
															return 34800, K, o, s, U, A, V, ...;
														end;
													end;
												else
													if 14130 > d then
														if d == 7259 then
															K = hK(c, ...);
															return 85602, K, o, s, U, A, V, ...;
														end;
													else
														if d == 21001 then
															if Om(V) == F then
																k = C(hT(((hH or dJ)) .. (n .. (A .. (dU .. V))), 0));
																return nil, K, o, s, U, A, V, ...;
															end;
															return 31088, K, o, s, U, A, V, ...;
														end;
													end;
												end;
											else
												if 65789.5 > d then
													if d < 40388.5 then
														if d == 34800 then
															V = K > 1 and hK(2, ...) or dk;
															return 21001, K, o, s, U, A, V, ...;
														end;
													else
														if d == 45977 then
															U = hl(s, 1);
															return 25815, K, o, s, U, A, V, ...;
														end;
													end;
												else
													if d > 85669 then
														if 90653 > d then
															if d == 85736 then
																o = ...;
																return 95570, K, o, s, U, A, V, ...;
															end;
														else
															if d == 95570 then
																if o then
																	k = C(...);
																	return nil, K, o, s, U, A, V, ...;
																end;
																return 33432, K, o, s, U, A, V, ...;
															end;
														end;
													else
														if d == 85602 then
															if K == 0 then
																k = C(hT(dA, 2));
																return nil, K, o, s, U, A, V, ...;
															end;
															return 85736, K, o, s, U, A, V, ...;
														end;
													end;
												end;
											end;
										end;
										local N = 7259;
										while N do
											N, d, K, o, s, U, A = b(N, d, K, o, s, U, A, ...);
										end;
										if k then
											return V(k, 1, k.n);
										end;
									end;
									local function hj(d, ...)
										local K;
										local o;
										local s;
										local U;
										local A;
										local k = tL.unpack or qH;
										local function V(...)
											return { n = m("#", ...), ... };
										end;
										local function C(K, o, s, U, k, ...)
											if K > 39585 then
												if K < 47751 then
													if K == 44808 then
														o = hE();
														return 3696, o, s, U, k, ...;
													end;
												else
													if K > 67467 then
														if K == 84240 then
															A = V(dY(k, 1, k[-3844885]));
															return nil, o, s, U, k, ...;
														end;
													else
														if K == 50694 then
															U = o[e];
															return 34362, o, s, U, k, ...;
														end;
													end;
												end;
											else
												if 10693 > K then
													if K == 3696 then
														s = o[y];
														return 50694, o, s, U, k, ...;
													end;
												else
													if K > 26026 then
														if K == 34362 then
															k = hI(ho(d, ...));
															return 17690, o, s, U, k, ...;
														end;
													else
														if K == 17690 then
															if not k[1] then
																for d = s + 1, o[y], 1 do
																	o[d] = nil;
																end;
																o[y] = s;
																o[e] = U;
															end;
															return 84240, o, s, U, k, ...;
														end;
													end;
												end;
											end;
										end;
										local b = 44808;
										while b do
											b, K, o, s, U = C(b, K, o, s, U, ...);
										end;
										if A then
											return k(A, 1, A.n);
										end;
									end;
									local function hO(d, K, ...)
										local o;
										local s;
										local U;
										local A;
										local k;
										local V = tL.unpack or qH;
										local function C(...)
											return { n = m("#", ...), ... };
										end;
										local function b(o, s, U, A, V, ...)
											if 31564 > o then
												if 13350 > o then
													if o == 8765 then
														k = C(dY(V, 1, V[-3844885]));
														return nil, s, U, A, V, ...;
													end;
												else
													if 23939 > o then
														if o == 17935 then
															V = hI(hs(d, K, ...));
															return 87499, s, U, A, V, ...;
														end;
													else
														if o == 29943 then
															U = s[y];
															return 33185, s, U, A, V, ...;
														end;
													end;
												end;
											else
												if o > 40154.5 then
													if o > 67311.5 then
														if o == 87499 then
															if not V[1] then
																for d = U + 1, s[y], 1 do
																	s[d] = nil;
																end;
																s[y] = U;
																s[e] = A;
															end;
															return 8765, s, U, A, V, ...;
														end;
													else
														if o == 47124 then
															s = hE();
															return 29943, s, U, A, V, ...;
														end;
													end;
												else
													if o == 33185 then
														A = s[e];
														return 17935, s, U, A, V, ...;
													end;
												end;
											end;
										end;
										local N = 47124;
										while N do
											N, o, s, U, A = b(N, o, s, U, A, ...);
										end;
										if k then
											return V(k, 1, k.n);
										end;
									end;
									local function hR(d)
										local K;
										local o;
										local s = tL.unpack or qH;
										local function U(...)
											return { n = m("#", ...), ... };
										end;
										local function A(K, s)
											if K < 63264.5 then
												if K == 51048 then
													for K = 1, #d, 1 do
														local o = d:sub(K, K);
														if not J[dV](dC, o, 1, true) then
															hT(db, 2);
														end;
														if s[o] then
															hT(dI, 2);
														end;
														s[o] = true;
													end;
													return nil, s;
												end;
											else
												if K > 85786 then
													if K == 96091 then
														s = {};
														return 51048, s;
													end;
												else
													if K == 75481 then
														if Om(d) ~= F then
															o = U();
															return nil, s;
														end;
														return 96091, s;
													end;
												end;
											end;
										end;
										local k = 75481;
										while k do
											k, K = A(k, K);
										end;
										if o then
											return s(o, 1, o.n);
										end;
									end;
									local function hq(d, K, o)
										local s;
										local U;
										local A;
										local k;
										local V;
										local C;
										local b;
										local N;
										local S = tL.unpack or qH;
										local function B(...)
											return { n = m("#", ...), ... };
										end;
										local function z(s, U, A, k, V, C, b, S)
											if 61922.5 > s then
												if s < 47833 then
													if s < 19006.5 then
														if s == 5028 then
															if Om(d) == ds then
																if d == 0 then
																	if Om(U) ~= F then
																		N = B(hC(d, U));
																		return nil, U, A, k, V, C, b, S;
																	end;
																	local K = {};
																	for d = 1, #U, 1 do
																		local o = U:sub(d, d);
																		if o == y then
																			K[d] = r;
																		elseif o == j then
																			K[d] = dD;
																		elseif o == dS then
																			K[d] = -1;
																		elseif o == dB then
																			K[d] = hq;
																		elseif o == dz then
																			K[d] = 0;
																		else
																			K[d] = nil;
																		end;
																	end;
																	N = B(dY(K, 1, #U));
																	return nil, U, A, k, V, C, b, S;
																end;
																k = hl(A, d);
																if not k then
																	if A[y] > 0 and Om(U) == F then
																		local d = {};
																		local K = #U;
																		if U:find(dz) then
																			K = K + 1;
																		end;
																		N = B(dY(d, 1, K));
																		return nil, U, A, k, V, C, b, S;
																	end;
																	N = B(hC(d + 1, U));
																	return nil, U, A, k, V, C, b, S;
																end;
																V = k[2];
															else
																if not hN[d] then
																	N = B(hC(d, U));
																	return nil, U, A, k, V, C, b, S;
																end;
																V = d;
																k = { [2] = d, [3] = hN[d] };
															end;
															return 83867, U, A, k, V, C, b, S;
														end;
													else
														if s < 37224.5 then
															if s == 32985 then
																N = B(dY(b, 1, S));
																return nil, U, A, k, V, C, b, S;
															end;
														else
															if s == 41464 then
																for d = 1, #U, 1 do
																	local K = U:sub(d, d);
																	if K == y then
																		b[d] = C and C[8732370] or x;
																	elseif K == j then
																		b[d] = hH;
																	elseif K == dS then
																		b[d] = (k and k[4]) or (C and C[2101668]) or -1;
																	elseif K == dB then
																		b[d] = V;
																	elseif K == dz then
																		b[d] = C and #((C[14504425] or {})) or 0;
																		b[d + 1] = C and C[11953363] or false;
																	else
																		b[d] = nil;
																	end;
																end;
																return 54202, U, A, k, V, C, b, S;
															end;
														end;
													end;
												else
													if s < 58877 then
														if s > 56288.5 then
															if s == 58375 then
																U = K;
																return 92878, U, A, k, V, C, b, S;
															end;
														else
															if s == 54202 then
																S = #U;
																return 62339, U, A, k, V, C, b, S;
															end;
														end;
													else
														if 60442.5 > s then
															if s == 59379 then
																C = k and k[3];
																return 86942, U, A, k, V, C, b, S;
															end;
														else
															if s == 61506 then
																A = hE();
																return 91763, U, A, k, V, C, b, S;
															end;
														end;
													end;
												end;
											else
												if s < 85242 then
													if s > 68518.5 then
														if s < 79282.5 then
															if s == 74698 then
																if Om(d) == dN then
																	local s = ht[d];
																	if not s or s[y] == 0 then
																		N = B(hC(d, K, o));
																		return nil, U, A, k, V, C, b, S;
																	end;
																	local z = hh(K) or 0;
																	local t;
																	if z == 0 then
																		t = s[s[y]];
																	else
																		t = s[(s[y] - z) + 1];
																	end;
																	local D = o;
																	if Om(D) ~= F then
																		N = B(hC(d, K, o));
																		return nil, U, A, k, V, C, b, S;
																	end;
																	hR(D);
																	if not t then
																		if Om(D) ~= F then
																			N = B(nil);
																			return nil, U, A, k, V, C, b, S;
																		end;
																		local d = {};
																		N = B(dY(d, 1, #D));
																		return nil, U, A, k, V, C, b, S;
																	end;
																	local E = t[3];
																	local l = {};
																	for d = 1, #D, 1 do
																		local K = D:sub(d, d);
																		if K == y then
																			l[d] = E and E[8732370] or x;
																		elseif K == j then
																			l[d] = hH;
																		elseif K == dS then
																			l[d] = t[4] or (E and E[2101668]) or -1;
																		elseif K == dB then
																			l[d] = t[2];
																		elseif K == dz then
																			l[d] = E and #((E[14504425] or {})) or 0;
																			l[d + 1] = E and E[11953363] or false;
																		else
																			l[d] = nil;
																		end;
																	end;
																	local r = #D;
																	if D:find(dz) then
																		r = r + 1;
																	end;
																	N = B(dY(l, 1, r));
																	return nil, U, A, k, V, C, b, S;
																end;
																return 58375, U, A, k, V, C, b, S;
															end;
														else
															if s == 83867 then
																if Om(U) ~= F then
																	N = B(hC(d, U));
																	return nil, U, A, k, V, C, b, S;
																end;
																return 59379, U, A, k, V, C, b, S;
															end;
														end;
													else
														if s == 62339 then
															if U:find(dz) then
																S = S + 1;
															end;
															return 32985, U, A, k, V, C, b, S;
														end;
													end;
												else
													if s > 89352.5 then
														if 92320.5 > s then
															if s == 91763 then
																if Om(d) == ds then
																	local K = hl(A, 1);
																	local o = K and K[5] or 0;
																	if o > 0 then
																		if d <= o then
																			N = B(hC(d + 1, U));
																			return nil, U, A, k, V, C, b, S;
																		end;
																		d = d - o;
																	end;
																end;
																return 5028, U, A, k, V, C, b, S;
															end;
														else
															if s == 92878 then
																if Om(d) == ds and d < 0 then
																	hT(dt, 2);
																end;
																return 86617, U, A, k, V, C, b, S;
															end;
														end;
													else
														if s > 86779.5 then
															if s == 86942 then
																b = {};
																return 41464, U, A, k, V, C, b, S;
															end;
														else
															if s == 86617 then
																hR(U);
																return 61506, U, A, k, V, C, b, S;
															end;
														end;
													end;
												end;
											end;
										end;
										local t = 74698;
										while t do
											t, s, U, A, k, V, C, b = z(t, s, U, A, k, V, C, b);
										end;
										if N then
											return S(N, 1, N.n);
										end;
									end;
									local function hP(...)
										local d;
										local K;
										local o, s, U;
										local A;
										local k;
										local V;
										local C = tL.unpack or qH;
										local function b(...)
											return { n = m("#", ...), ... };
										end;
										local function N(d, K, o, s, U, A, k, C, ...)
											if d > 66669.5 then
												if d < 89017.5 then
													if d < 82945 then
														if d == 78643 then
															if Om(o) == dN then
																s = ht[o] or { [y] = 0 };
																A = K[2];
																U = hh(K[3]) or 0;
															else
																s = hE();
																A = o;
																U = hh(K[2]) or 1;
															end;
															return 1989, K, o, s, U, A, k, C, ...;
														end;
													else
														if d == 87247 then
															V = b(tL[dM](k, dm) .. dm);
															return nil, K, o, s, U, A, k, C, ...;
														end;
													end;
												else
													if 93033.5 > d then
														if d == 90788 then
															for d = C, 1, -1 do
																local K = s[d];
																if K then
																	local d = K[3];
																	local o = d and d[8732370] or x;
																	local s = K[4] or (d and d[2101668]) or 0;
																	local U = ((hH or dJ)) .. (n .. s);
																	if o ~= x then
																		U = U .. (dH .. o);
																	end;
																	k[#k + 1] = U;
																end;
															end;
															return 87247, K, o, s, U, A, k, C, ...;
														end;
													else
														if d < 95695 then
															if d == 95279 then
																C = s[y] - U;
																return 44102, K, o, s, U, A, k, C, ...;
															end;
														else
															if d == 96111 then
																if A ~= nil then
																	k[#k + 1] = hZ(A);
																end;
																return 95279, K, o, s, U, A, k, C, ...;
															end;
														end;
													end;
												end;
											else
												if d < 45173.5 then
													if d > 23045.5 then
														if d == 44102 then
															if A ~= nil or Om(K[1]) ~= dN then
																C = C + 1;
															end;
															return 90788, K, o, s, U, A, k, C, ...;
														end;
													else
														if d == 1989 then
															k = {};
															return 96111, K, o, s, U, A, k, C, ...;
														end;
													end;
												else
													if d < 50470.5 then
														if d == 46245 then
															K = hI(...);
															return 54696, K, o, s, U, A, k, C, ...;
														end;
													else
														if d == 54696 then
															o = K[1];
															return 78643, K, o, s, U, A, k, C, ...;
														end;
													end;
												end;
											end;
										end;
										local S = 46245;
										while S do
											S, d, K, o, s, U, A, k = N(S, d, K, o, s, U, A, k, ...);
										end;
										if V then
											return C(V, 1, V.n);
										end;
									end;
									local hW;
									local hw;
									local function hF(d, K, o, s, U, A, k)
										local V, C;
										local b, N;
										local S, B, z, t;
										local E;
										local l, r, p, c, f, a, j, R;
										local v;
										local x = 1;
										while true do
											if x <= 3 then
												if x <= 1 then
													if x == 1 then
														V, C = d[14467841], d[2740438];
														x = 2;
													end;
												else
													if x <= 2 then
														if x == 2 then
															b, N = V[5252006], V[14136061];
															x = 3;
														end;
													else
														if x == 3 then
															S, B, z, t = V[7523420], V[8466996], V[3898373], V[10670481];
															x = 4;
														end;
													end;
												end;
											else
												if x <= 4 then
													if x == 4 then
														E = 1;
														x = 5;
													end;
												else
													if x <= 5 then
														if x == 5 then
															v = o[4];
															x = 6;
														end;
													else
														if x == 6 then
															while true do
																local V = E;
																E = E + 1;
																l = b[V];
																local x = N[V];
																if x and x ~= v then
																	v = x;
																	o[4] = x;
																	hM[P] = x;
																end;
																r = S[V];
																if l < 0 then
																	l = -l;
																	j = l % 65;
																	a = ((l - j)) / 65;
																	l = j;
																	if a ~= v then
																		v = a;
																		o[4] = a;
																		hM[P] = a;
																	end;
																end;
																if l <= 38 then
																	if l <= 25 then
																		if l <= 11 then
																			if l <= 6 then
																				if l <= 5 then
																					if l <= 2 then
																						if l <= 1 then
																							if l == 1 then
																								p = B[V];
																								o[1] = nil;
																								o[2] = nil;
																								o[3] = nil;
																								A[y] = k;
																								return s[r], s[p];
																							else
																								hm(l);
																							end;
																						else
																							if l == 2 then
																								p = B[V];
																								c = z[V];
																								s[r] = s[p] ^ s[c];
																							else
																								hm(l);
																							end;
																						end;
																					else
																						if l <= 3 then
																							if l == 3 then
																								p = B[V];
																								c = z[V];
																								s[r] = s[p] + s[c];
																							else
																								hm(l);
																							end;
																						else
																							if l <= 4 then
																								if l == 4 then
																									p = B[V];
																									s[r] = not s[p];
																								else
																									hm(l);
																								end;
																							else
																								if l == 5 then
																									p = B[V];
																									c = z[V];
																									s[r] = s[p] > s[c];
																								else
																									hm(l);
																								end;
																							end;
																						end;
																					end;
																				else
																					if l == 6 then
																						p = B[V];
																						s[r] = C[p];
																					else
																						hm(l);
																					end;
																				end;
																			else
																				if l <= 9 then
																					if l <= 8 then
																						if l <= 7 then
																							if l == 7 then
																								s[r] = hW[D];
																							else
																								hm(l);
																							end;
																						else
																							if l == 8 then
																								p = B[V];
																								c = z[V];
																								s[r] = s[p] .. s[c];
																							else
																								hm(l);
																							end;
																						end;
																					else
																						if l == 9 then
																							p = B[V];
																							c = z[V];
																							a = hh(s[r]);
																							if a == nil then
																								hT(dR .. (Om(s[r]) .. dq), 0);
																							end;
																							s[r] = a;
																							a = hh(s[p]);
																							if a == nil then
																								hT(dP .. (Om(s[p]) .. dq), 0);
																							end;
																							s[p] = a;
																							a = hh(s[c]);
																							if a == nil then
																								hT(dW .. (Om(s[c]) .. dq), 0);
																							end;
																							s[c] = a;
																						else
																							hm(l);
																						end;
																					end;
																				else
																					if l <= 10 then
																						if l == 10 then
																							p = B[V];
																							c = z[V];
																							s[r] = s[p] - s[c];
																						else
																							hm(l);
																						end;
																					else
																						if l == 11 then
																							s[r] = nil;
																						else
																							hm(l);
																						end;
																					end;
																				end;
																			end;
																		else
																			if l <= 12 then
																				if l == 12 then
																					p = B[V];
																					s[r] = s[p];
																				else
																					hm(l);
																				end;
																			else
																				if l <= 14 then
																					if l <= 13 then
																						if l == 13 then
																							p = B[V];
																							c = z[V];
																							f = t[V];
																							a = s[p];
																							if r ~= 0 then
																								s[r] = nil;
																							end;
																							if dX and (a == dX and ((s[c[1]] == nil or s[c[1]] == 1))) then
																								if not o[1] then
																									o[1] = dX(o[2]);
																								end;
																								if f == -1 then
																									s[r] = { [-3844885] = 1, o[1] };
																								elseif f == 2 then
																									s[r], s[r + 1] = o[1], nil;
																								elseif f == 1 then
																									s[r] = o[1];
																								end;
																							else
																								local d = hN[a];
																								local K = d == nil and not hS[a];
																								if K then
																									o[5] = ((o[5] or 0)) + 1;
																								end;
																								if f == -1 then
																									s[r] = hI(a(s[c[1]], s[c[2]]));
																								elseif f == 2 then
																									s[r], s[r + 1] = a(s[c[1]], s[c[2]]);
																								elseif f == 1 then
																									s[r] = a(s[c[1]], s[c[2]]);
																								else
																									a(s[c[1]], s[c[2]]);
																								end;
																								if K then
																									o[5] = o[5] - 1;
																								end;
																							end;
																						else
																							hm(l);
																						end;
																					else
																						if l == 14 then
																							p = B[V];
																							c = z[V];
																							f = t[V];
																							if s[f] ~= s[f] then
																								s[r] = false;
																							elseif s[f] > 0 then
																								s[r] = s[p] <= s[c];
																							else
																								s[r] = s[p] >= s[c];
																							end;
																						else
																							hm(l);
																						end;
																					end;
																				else
																					if l <= 23 then
																						if l <= 21 then
																							if l <= 17 then
																								if l <= 15 then
																									if l == 15 then
																										o[1] = nil;
																										o[2] = nil;
																										o[3] = nil;
																										A[y] = k;
																										return;
																									else
																										hm(l);
																									end;
																								else
																									if l <= 16 then
																										if l == 16 then
																											p = B[V];
																											if dX and not o[1] then
																												o[1] = dX(o[2]);
																											end;
																											a = o[1][C[p]];
																											if a == dX then
																												a = hW[dE];
																											elseif a == di then
																												a = hW[dl];
																											elseif a == hA then
																												a = hW[dr];
																											elseif a == hU then
																												a = hW[dc];
																											elseif a == ho then
																												a = hW[dy];
																											elseif a == hs then
																												a = hW[de];
																											elseif a == hT then
																												a = hW[dj];
																											elseif a == hG then
																												a = hW[dO];
																											end;
																											s[r] = a;
																										else
																											hm(l);
																										end;
																									else
																										if l == 17 then
																											p = B[V];
																											c = z[V];
																											s[r] = s[p][c];
																										else
																											hm(l);
																										end;
																									end;
																								end;
																							else
																								if l <= 19 then
																									if l <= 18 then
																										if l == 18 then
																											p = B[V];
																											c = z[V];
																											s[r] = s[p] == s[c];
																										else
																											hm(l);
																										end;
																									else
																										if l == 19 then
																											p = B[V];
																											c = z[V];
																											if Om(c) == dw then
																												for d = 1, #c, 1 do
																													s[r][(p + d) - 1] = s[c[d]];
																												end;
																											else
																												a = s[c];
																												for d = 1, a[-3844885], 1 do
																													s[r][(p + d) - 1] = a[d];
																												end;
																											end;
																										else
																											hm(l);
																										end;
																									end;
																								else
																									if l <= 20 then
																										if l == 20 then
																											p = B[V];
																											K[r][1] = s[p];
																										else
																											hm(l);
																										end;
																									else
																										if l == 21 then
																											p = B[V];
																											f = t[V];
																											a = s[p];
																											if r ~= 0 then
																												s[r] = nil;
																											end;
																											if dX and a == dX then
																												if not o[1] then
																													o[1] = dX(o[2]);
																												end;
																												if f == -1 then
																													s[r] = { [-3844885] = 1, o[1] };
																												elseif f == 2 then
																													s[r], s[r + 1] = o[1], nil;
																												elseif f == 1 then
																													s[r] = o[1];
																												end;
																											else
																												local d = hN[a];
																												local K = d == nil and not hS[a];
																												if K then
																													o[5] = ((o[5] or 0)) + 1;
																												end;
																												if f == -1 then
																													s[r] = hI(a());
																												elseif f == 2 then
																													s[r], s[r + 1] = a();
																												elseif f == 1 then
																													s[r] = a();
																												else
																													a();
																												end;
																												if K then
																													o[5] = o[5] - 1;
																												end;
																											end;
																										else
																											hm(l);
																										end;
																									end;
																								end;
																							end;
																						else
																							if l <= 22 then
																								if l == 22 then
																									p = B[V];
																									c = z[V];
																									f = t[V];
																									a = s[p];
																									if r ~= 0 then
																										s[r] = nil;
																									end;
																									if dX and (a == dX and ((s[c[1]] == nil or s[c[1]] == 1))) then
																										if not o[1] then
																											o[1] = dX(o[2]);
																										end;
																										if f == -1 then
																											s[r] = { [-3844885] = 1, o[1] };
																										elseif f == 2 then
																											s[r], s[r + 1] = o[1], nil;
																										elseif f == 1 then
																											s[r] = o[1];
																										end;
																									else
																										local d = hN[a];
																										local K = d == nil and not hS[a];
																										if K then
																											o[5] = ((o[5] or 0)) + 1;
																										end;
																										if f == -1 then
																											s[r] = hI(a(s[c[1]]));
																										elseif f == 2 then
																											s[r], s[r + 1] = a(s[c[1]]);
																										elseif f == 1 then
																											s[r] = a(s[c[1]]);
																										else
																											a(s[c[1]]);
																										end;
																										if K then
																											o[5] = o[5] - 1;
																										end;
																									end;
																								else
																									hm(l);
																								end;
																							else
																								if l == 23 then
																									p = B[V];
																									if dX and not o[1] then
																										o[1] = dX(o[2]);
																									end;
																									o[1][C[r]] = s[p];
																								else
																									hm(l);
																								end;
																							end;
																						end;
																					else
																						if l <= 24 then
																							if l == 24 then
																								p = B[V];
																								c = z[V];
																								s[r] = s[p] * s[c];
																							else
																								hm(l);
																							end;
																						else
																							if l == 25 then
																								s[r] = nil;
																								s[r] = {};
																							else
																								hm(l);
																							end;
																						end;
																					end;
																				end;
																			end;
																		end;
																	else
																		if l <= 26 then
																			if l == 26 then
																				p = B[V];
																				c = z[V];
																				s[r][s[p]] = s[c];
																			else
																				hm(l);
																			end;
																		else
																			if l <= 34 then
																				if l <= 30 then
																					if l <= 28 then
																						if l <= 27 then
																							if l == 27 then
																								p = B[V];
																								s[r] = -s[p];
																							else
																								hm(l);
																							end;
																						else
																							if l == 28 then
																								p = B[V];
																								c = z[V];
																								s[r] = s[p] <= s[c];
																							else
																								hm(l);
																							end;
																						end;
																					else
																						if l <= 29 then
																							if l == 29 then
																								p = B[V];
																								a = ((d[4875535] or {}))[p];
																								local U = a[14437437];
																								j = {};
																								if U then
																									for d = 1, #U, 1 do
																										local o = U[d];
																										if o < 0 then
																											j[d] = K[-o];
																										else
																											j[d] = s[o];
																										end;
																									end;
																								end;
																								if dX and not o[1] then
																									o[1] = dX(o[2]);
																								end;
																								s[r] = hw(a, j, o[1]);
																							else
																								hm(l);
																							end;
																						else
																							if l == 30 then
																								a = s[r];
																								if dX and a == dX then
																									if not o[1] then
																										o[1] = dX(o[2]);
																									end;
																									local d = o[1];
																									o[1] = nil;
																									o[2] = nil;
																									o[3] = nil;
																									A[y] = k;
																									return d;
																								end;
																								if a == o[2] then
																									local K, o = hB(d);
																									s, U = K, o;
																									E = 1;
																								else
																									if hN[a] == nil and not hS[a] then
																										o[5] = ((o[5] or 0)) + 1;
																									end;
																									local d = hI(a());
																									o[1] = nil;
																									o[2] = nil;
																									o[3] = nil;
																									A[y] = k;
																									return dY(d, 1, d[-3844885]);
																								end;
																							else
																								hm(l);
																							end;
																						end;
																					end;
																				else
																					if l <= 31 then
																						if l == 31 then
																							s[r] = nil;
																						else
																							hm(l);
																						end;
																					else
																						if l <= 32 then
																							if l == 32 then
																								p = B[V];
																								a = s[p];
																								s[r] = nil;
																								s[r] = { a };
																							else
																								hm(l);
																							end;
																						else
																							if l <= 33 then
																								if l == 33 then
																									p = B[V];
																									s[r] = s[p][1];
																								else
																									hm(l);
																								end;
																							else
																								if l == 34 then
																									p = B[V];
																									c = z[V];
																									f = t[V];
																									s[r] = s[p] + s[c];
																									s[r] = s[r] - s[f];
																								else
																									hm(l);
																								end;
																							end;
																						end;
																					end;
																				end;
																			else
																				if l <= 35 then
																					if l == 35 then
																						E = r;
																					else
																						hm(l);
																					end;
																				else
																					if l <= 36 then
																						if l == 36 then
																							a = s[r];
																							j = Om(a);
																							if j == ds or j == F or j == dF then
																								hT(dQ .. (j .. dv), 2);
																							end;
																						else
																							hm(l);
																						end;
																					else
																						if l <= 37 then
																							if l == 37 then
																								p = B[V];
																								a = s[r];
																								s[r] = nil;
																								if a then
																									E = p;
																								end;
																							else
																								hm(l);
																							end;
																						else
																							if l == 38 then
																								p = B[V];
																								c = z[V];
																								s[r] = nil;
																							else
																								hm(l);
																							end;
																						end;
																					end;
																				end;
																			end;
																		end;
																	end;
																else
																	if l <= 39 then
																		if l == 39 then
																			p = B[V];
																			c = z[V];
																			f = t[V];
																			if c == 0 then
																				a = s[r] + 1;
																				s[r] = a;
																				if a <= s[p] then
																					E = f;
																				end;
																			else
																				a = s[r] + s[c];
																				s[r] = a;
																				if a ~= a then
 
																				elseif s[c] ~= s[c] then
 
																				elseif s[c] > 0 then
																					if a <= s[p] then
																						E = f;
																					end;
																				else
																					if a >= s[p] then
																						E = f;
																					end;
																				end;
																			end;
																		else
																			hm(l);
																		end;
																	else
																		if l <= 41 then
																			if l <= 40 then
																				if l == 40 then
																					p = B[V];
																					c = z[V];
																					a = { [-3844885] = 0 };
																					for d, K in hu(p) do
																						a[-3844885] = a[-3844885] + 1;
																						a[a[-3844885]] = s[K];
																					end;
																					if c ~= 0 then
																						j = s[c];
																						for d = 1, j[-3844885], 1 do
																							a[-3844885] = a[-3844885] + 1;
																							a[a[-3844885]] = j[d];
																						end;
																					end;
																					s[r] = a;
																				else
																					hm(l);
																				end;
																			else
																				if l == 41 then
																					p = B[V];
																					a = s[r];
																					s[r] = nil;
																					if not a then
																						E = p;
																					end;
																				else
																					hm(l);
																				end;
																			end;
																		else
																			if l <= 55 then
																				if l <= 44 then
																					if l <= 43 then
																						if l <= 42 then
																							if l == 42 then
																								p = B[V];
																								if dX and not o[1] then
																									o[1] = dX(o[2]);
																								end;
																								s[r] = nil;
																								s[r] = o[1][C[p]];
																							else
																								hm(l);
																							end;
																						else
																							if l == 43 then
																								p = B[V];
																								a, j = s[r], s[p];
																								if dX and (a == dX and ((j[-3844885] == 0 or j[1] == nil or j[1] == 1))) then
																									if not o[1] then
																										o[1] = dX(o[2]);
																									end;
																									local d = o[1];
																									o[1] = nil;
																									o[2] = nil;
																									o[3] = nil;
																									A[y] = k;
																									return d;
																								end;
																								if a == o[2] then
																									local K, o = hB(d, dY(j, 1, j[-3844885]));
																									s, U = K, o;
																									E = 1;
																								else
																									if hN[a] == nil and not hS[a] then
																										o[5] = ((o[5] or 0)) + 1;
																									end;
																									local d = hI(a(dY(j, 1, j[-3844885])));
																									o[1] = nil;
																									o[2] = nil;
																									o[3] = nil;
																									A[y] = k;
																									return dY(d, 1, d[-3844885]);
																								end;
																							else
																								hm(l);
																							end;
																						end;
																					else
																						if l == 44 then
																							p = B[V];
																							s[r] = #s[p];
																						else
																							hm(l);
																						end;
																					end;
																				else
																					if l <= 53 then
																						if l <= 47 then
																							if l <= 45 then
																								if l == 45 then
																									o[1] = nil;
																									o[2] = nil;
																									o[3] = nil;
																									A[y] = k;
																									return s[r];
																								else
																									hm(l);
																								end;
																							else
																								if l <= 46 then
																									if l == 46 then
																										p = B[V];
																										c = z[V];
																										s[r] = s[p] ~= s[c];
																									else
																										hm(l);
																									end;
																								else
																									if l == 47 then
																										p = B[V];
																										c = z[V];
																										o[1] = nil;
																										o[2] = nil;
																										o[3] = nil;
																										A[y] = k;
																										return s[r], s[p], s[c];
																									else
																										hm(l);
																									end;
																								end;
																							end;
																						else
																							if l <= 50 then
																								if l <= 48 then
																									if l == 48 then
																										p = B[V];
																										c = z[V];
																										s[r] = s[p] < s[c];
																									else
																										hm(l);
																									end;
																								else
																									if l <= 49 then
																										if l == 49 then
																											p = B[V];
																											c = z[V];
																											s[r] = s[p] / s[c];
																										else
																											hm(l);
																										end;
																									else
																										if l == 50 then
																											p = B[V];
																											c = z[V];
																											f = t[V];
																											a = s[r];
																											j = s[p];
																											R = s[c];
																											local d, K;
																											if hd and a == hd then
																												d, K = hd(j, R);
																											elseif dX and (a == dX and ((j == nil or j == 1))) then
																												if not o[1] then
																													o[1] = dX(o[2]);
																												end;
																												d, K = o[1], nil;
																											else
																												local s = hN[a];
																												local U = s == nil and not hS[a];
																												local k;
																												if s ~= nil then
																													k = A[e] or 0;
																													A[e] = k + 2;
																													if A[e] > 1000000 then
																														hT(dx, 2);
																													end;
																												end;
																												if U then
																													o[5] = ((o[5] or 0)) + 1;
																												end;
																												d, K = a(j, R);
																												if U then
																													o[5] = o[5] - 1;
																												end;
																												if k then
																													A[e] = k;
																												end;
																											end;
																											if d == nil then
																												E = f[1];
																											else
																												s[c] = d;
																												a = f[2];
																												if a < 0 then
																													s[-a] = { d };
																												else
																													s[a] = d;
																												end;
																												a = f[3];
																												if a < 0 then
																													s[-a] = { K };
																												else
																													s[a] = K;
																												end;
																												if f[4] ~= 0 then
																													E = f[4];
																												end;
																											end;
																										else
																											hm(l);
																										end;
																									end;
																								end;
																							else
																								if l <= 52 then
																									if l <= 51 then
																										if l == 51 then
																											p = B[V];
																											c = z[V];
																											f = t[V];
																											a = s[p];
																											if r ~= 0 then
																												s[r] = nil;
																											end;
																											if dX and (a == dX and ((s[c[1]] == nil or s[c[1]] == 1))) then
																												if not o[1] then
																													o[1] = dX(o[2]);
																												end;
																												if f == -1 then
																													s[r] = { [-3844885] = 1, o[1] };
																												elseif f == 2 then
																													s[r], s[r + 1] = o[1], nil;
																												elseif f == 1 then
																													s[r] = o[1];
																												end;
																											else
																												local d = hN[a];
																												local K = d == nil and not hS[a];
																												if K then
																													o[5] = ((o[5] or 0)) + 1;
																												end;
																												if f == -1 then
																													s[r] = hI(a(s[c[1]], s[c[2]], s[c[3]]));
																												elseif f == 2 then
																													s[r], s[r + 1] = a(s[c[1]], s[c[2]], s[c[3]]);
																												elseif f == 1 then
																													s[r] = a(s[c[1]], s[c[2]], s[c[3]]);
																												else
																													a(s[c[1]], s[c[2]], s[c[3]]);
																												end;
																												if K then
																													o[5] = o[5] - 1;
																												end;
																											end;
																										else
																											hm(l);
																										end;
																									else
																										if l == 52 then
																											p = B[V];
																											c = z[V];
																											s[r] = s[p] % s[c];
																										else
																											hm(l);
																										end;
																									end;
																								else
																									if l == 53 then
																										p = B[V];
																										s[r] = K[p][1];
																									else
																										hm(l);
																									end;
																								end;
																							end;
																						end;
																					else
																						if l <= 54 then
																							if l == 54 then
																								for d = 1, #r, 1 do
																									s[r[d]] = nil;
																								end;
																							else
																								hm(l);
																							end;
																						else
																							if l == 55 then
																								p = B[V];
																								a = s[r];
																								if dX and (a == dX and ((s[p[1]] == nil or s[p[1]] == 1))) then
																									if not o[1] then
																										o[1] = dX(o[2]);
																									end;
																									local d = o[1];
																									o[1] = nil;
																									o[2] = nil;
																									o[3] = nil;
																									A[y] = k;
																									return d;
																								end;
																								if a == o[2] then
																									local K, o = hB(d, s[p[1]], s[p[2]]);
																									s, U = K, o;
																									E = 1;
																								else
																									if hN[a] == nil and not hS[a] then
																										o[5] = ((o[5] or 0)) + 1;
																									end;
																									local d = hI(a(s[p[1]], s[p[2]]));
																									o[1] = nil;
																									o[2] = nil;
																									o[3] = nil;
																									A[y] = k;
																									return dY(d, 1, d[-3844885]);
																								end;
																							else
																								hm(l);
																							end;
																						end;
																					end;
																				end;
																			else
																				if l <= 56 then
																					if l == 56 then
																						p = B[V];
																						c = z[V];
																						if r ~= p and r ~= c then
																							s[r] = nil;
																						end;
																						s[r] = s[p][s[c]];
																					else
																						hm(l);
																					end;
																				else
																					if l <= 60 then
																						if l <= 58 then
																							if l <= 57 then
																								if l == 57 then
																									a = s[r];
																									o[1] = nil;
																									o[2] = nil;
																									o[3] = nil;
																									A[y] = k;
																									return dY(a, 1, a[-3844885]);
																								else
																									hm(l);
																								end;
																							else
																								if l == 58 then
																									p = B[V];
																									a = s[r];
																									if dX and (a == dX and ((s[p[1]] == nil or s[p[1]] == 1))) then
																										if not o[1] then
																											o[1] = dX(o[2]);
																										end;
																										local d = o[1];
																										o[1] = nil;
																										o[2] = nil;
																										o[3] = nil;
																										A[y] = k;
																										return d;
																									end;
																									if a == o[2] then
																										local K, o = hB(d, s[p[1]]);
																										s, U = K, o;
																										E = 1;
																									else
																										if hN[a] == nil and not hS[a] then
																											o[5] = ((o[5] or 0)) + 1;
																										end;
																										local d = hI(a(s[p[1]]));
																										o[1] = nil;
																										o[2] = nil;
																										o[3] = nil;
																										A[y] = k;
																										return dY(d, 1, d[-3844885]);
																									end;
																								else
																									hm(l);
																								end;
																							end;
																						else
																							if l <= 59 then
																								if l == 59 then
																									p = B[V];
																									c = z[V];
																									a = s[r];
																									if a == nil then
																										j = s[p];
																										R = s[c];
																										if Om(j) == dw or Om(j) == F or Om(j) == dn then
																											hT(dg .. (R .. (dL .. Om(j))), 2);
																										end;
																									end;
																								else
																									hm(l);
																								end;
																							else
																								if l == 60 then
																									p = B[V];
																									c = z[V];
																									f = t[V];
																									a, j = s[p], s[c];
																									if r ~= 0 then
																										s[r] = nil;
																									end;
																									if dX and (a == dX and ((j[-3844885] == 0 or j[1] == nil or j[1] == 1))) then
																										if not o[1] then
																											o[1] = dX(o[2]);
																										end;
																										if f == -1 then
																											s[r] = { [-3844885] = 1, o[1] };
																										elseif f == 1 then
																											s[r] = o[1];
																										end;
																									else
																										local d = hN[a] == nil and not hS[a];
																										local K, U;
																										if hN[a] ~= nil then
																											K = A[e] or 0;
																											U = j[-3844885];
																											A[e] = K + U;
																											if A[e] > 1000000 then
																												hT(dx, 2);
																											end;
																										end;
																										if d then
																											o[5] = ((o[5] or 0)) + 1;
																										end;
																										if f == -1 then
																											s[r] = hI(a(dY(j, 1, j[-3844885])));
																										elseif f == 1 then
																											s[r] = a(dY(j, 1, j[-3844885]));
																										else
																											a(dY(j, 1, j[-3844885]));
																										end;
																										if d then
																											o[5] = o[5] - 1;
																										end;
																										if K then
																											A[e] = K;
																										end;
																									end;
																								else
																									hm(l);
																								end;
																							end;
																						end;
																					else
																						if l <= 62 then
																							if l <= 61 then
																								if l == 61 then
																									p = B[V];
																									a = s[r];
																									if dX and (a == dX and ((s[p[1]] == nil or s[p[1]] == 1))) then
																										if not o[1] then
																											o[1] = dX(o[2]);
																										end;
																										local d = o[1];
																										o[1] = nil;
																										o[2] = nil;
																										o[3] = nil;
																										A[y] = k;
																										return d;
																									end;
																									if a == o[2] then
																										local K, o = hB(d, s[p[1]], s[p[2]], s[p[3]]);
																										s, U = K, o;
																										E = 1;
																									else
																										if hN[a] == nil and not hS[a] then
																											o[5] = ((o[5] or 0)) + 1;
																										end;
																										local d = hI(a(s[p[1]], s[p[2]], s[p[3]]));
																										o[1] = nil;
																										o[2] = nil;
																										o[3] = nil;
																										A[y] = k;
																										return dY(d, 1, d[-3844885]);
																									end;
																								else
																									hm(l);
																								end;
																							else
																								if l == 62 then
																									p = B[V];
																									c = z[V];
																									s[r] = s[p] >= s[c];
																								else
																									hm(l);
																								end;
																							end;
																						else
																							if l <= 63 then
																								if l == 63 then
																									p = B[V];
																									s[r][1] = s[p];
																								else
																									hm(l);
																								end;
																							else
																								if l == 64 then
																									s[r] = U;
																								else
																									hm(l);
																								end;
																							end;
																						end;
																					end;
																				end;
																			end;
																		end;
																	end;
																end;
															end;
															x = 0;
														end;
													end;
												end;
											end;
											if x == 0 then
												break;
											end;
										end;
									end;
									local hQ;
									local hv;
									local hx = 1;
									while true do
										if hx <= 22 then
											if hx <= 11 then
												if hx <= 5 then
													if hx <= 2 then
														if hx <= 1 then
															if hx == 1 then
																z = U;
																hx = 2;
															end;
														else
															if hx == 2 then
																t, D, E, l, r, p, c, f, a, y, e, j, R, P, F, v, x, n, g, i, dd, dh, dT, dK, du, ds, dG, dZ, dJ, dU, dA, dk, dV, dC, db, dI, dN, dS, dB, dz, dt, dD, dH, dM, dm, dE, dl, dr, dp, dc, df, da, dy, de, dj, dO, dR, dq, dP, dW, dw, dF, dQ, dv, dx, dn, dg, dL = z[1], z[2], z[3], z[4], z[5], z[6], z[7], z[8], z[9], z[10], z[11], z[12], z[13], z[14], z[15], z[16], z[17], z[18], z[19], z[20], z[21], z[22], z[23], z[24], z[25], z[26], z[27], z[28], z[29], z[30], z[31], z[32], z[33], z[34], z[35], z[36], z[37], z[38], z[39], z[40], z[41], z[42], z[43], z[44], z[45], z[46], z[47], z[48], z[49], z[50], z[51], z[52], z[53], z[54], z[55], z[56], z[57], z[58], z[59], z[60], z[61], z[62], z[63], z[64], z[65], z[66], z[67], z[68];
																hx = 3;
															end;
														end;
													else
														if hx <= 3 then
															if hx == 3 then
																dX, di = K, s;
																hx = 4;
															end;
														else
															if hx <= 4 then
																if hx == 4 then
																	dY = A or tL[t];
																	hx = 5;
																end;
															else
																if hx == 5 then
																	hd = I;
																	hx = 6;
																end;
															end;
														end;
													end;
												else
													if hx <= 8 then
														if hx <= 6 then
															if hx == 6 then
																hh, hT = B, k;
																hx = 7;
															end;
														else
															if hx <= 7 then
																if hx == 7 then
																	hK, hu = b, W;
																	hx = 8;
																end;
															else
																if hx == 8 then
																	ho, hs = X, hX;
																	hx = 9;
																end;
															end;
														end;
													else
														if hx <= 9 then
															if hx == 9 then
																hG = L;
																hx = 10;
															end;
														else
															if hx <= 10 then
																if hx == 10 then
																	hZ = xr;
																	hx = 11;
																end;
															else
																if hx == 11 then
																	hJ = tL and tL[D];
																	hx = 12;
																end;
															end;
														end;
													end;
												end;
											else
												if hx <= 16 then
													if hx <= 13 then
														if hx <= 12 then
															if hx == 12 then
																hU = w;
																hx = 13;
															end;
														else
															if hx == 13 then
																hA = O or Z;
																hx = 14;
															end;
														end;
													else
														if hx <= 14 then
															if hx == 14 then
																hk = q and q[E];
																hx = 15;
															end;
														else
															if hx <= 15 then
																if hx == 15 then
																	hV = tL[l];
																	hx = 16;
																end;
															else
																if hx == 16 then
																	hC = hU and hU[r];
																	hx = 17;
																end;
															end;
														end;
													end;
												else
													if hx <= 19 then
														if hx <= 17 then
															if hx == 17 then
																hb = hU and hU[p];
																hx = 18;
															end;
														else
															if hx <= 18 then
																if hx == 18 then
																	hN = C({}, { [f] = a });
																	hx = 19;
																end;
															else
																if hx == 19 then
																	hS = {};
																	hx = 20;
																end;
															end;
														end;
													else
														if hx <= 20 then
															if hx == 20 then
																hz = { [y] = 0, [e] = 0 };
																hx = 21;
															end;
														else
															if hx <= 21 then
																if hx == 21 then
																	ht = C({}, { [f] = a });
																	hx = 22;
																end;
															else
																if hx == 22 then
																	hD = dX and dX(1) or o or M;
																	hx = 23;
																end;
															end;
														end;
													end;
												end;
											end;
										else
											if hx <= 33 then
												if hx <= 27 then
													if hx <= 24 then
														if hx <= 23 then
															if hx == 23 then
																hH = (hC and hC(1, j)) or R;
																hx = 24;
															end;
														else
															if hx == 24 then
																__Prometheus0x5b_line_state = { [P] = 1 };
																hx = 25;
															end;
														end;
													else
														if hx <= 25 then
															if hx == 25 then
																hM = __Prometheus0x5b_line_state;
																hx = 26;
															end;
														else
															if hx <= 26 then
																if hx == 26 then
																	__Prometheus0x5b_map_error = function(d)
																			local K;
																			local o;
																			local s = tL.unpack or qH;
																			local function U(...)
																				return { n = m("#", ...), ... };
																			end;
																			local function A(K, s)
																				if K > 55764.5 then
																					if K < 80897.5 then
																						if K == 76845 then
																							if s == d then
																								o = U(d);
																								return nil, s;
																							end;
																							return 34684, s;
																						end;
																					else
																						if K == 84950 then
																							s = d:gsub(v, x, 1);
																							return 76845, s;
																						end;
																					end;
																				else
																					if 22475.5 > K then
																						if K == 10267 then
																							if Om(d) ~= F then
																								o = U(d);
																								return nil, s;
																							end;
																							return 84950, s;
																						end;
																					else
																						if K == 34684 then
																							o = U(hH .. (n .. (hM[P] .. (g .. (xr(hM[i]) .. (dd .. s))))));
																							return nil, s;
																						end;
																					end;
																				end;
																			end;
																			local k = 10267;
																			while k do
																				k, K = A(k, K);
																			end;
																			if o then
																				return s(o, 1, o.n);
																			end;
																		end;
																	hx = 27;
																end;
															else
																if hx == 27 then
																	hW = {
																			[dE] = hc,
																			[dl] = hf,
																			[dr] = ha,
																			[dp] = ha,
																			[dc] = C({ [r] = hq, [p] = hP, [df] = hq }, { [da] = hU }),
																			[dy] = hj,
																			[de] = hO,
																			[dj] = hy,
																			[dO] = he,
																			[D] = hp,
																		};
																	hx = 28;
																end;
															end;
														end;
													end;
												else
													if hx <= 30 then
														if hx <= 28 then
															if hx == 28 then
																hS[hW[dE]] = true;
																hx = 29;
															end;
														else
															if hx <= 29 then
																if hx == 29 then
																	hS[hW[dl]] = true;
																	hx = 30;
																end;
															else
																if hx == 30 then
																	hS[hW[dr]] = true;
																	hx = 31;
																end;
															end;
														end;
													else
														if hx <= 31 then
															if hx == 31 then
																hS[hW[dp]] = true;
																hx = 32;
															end;
														else
															if hx <= 32 then
																if hx == 32 then
																	hS[hW[dy]] = true;
																	hx = 33;
																end;
															else
																if hx == 33 then
																	hS[hW[de]] = true;
																	hx = 34;
																end;
															end;
														end;
													end;
												end;
											else
												if hx <= 39 then
													if hx <= 36 then
														if hx <= 34 then
															if hx == 34 then
																hS[hW[dj]] = true;
																hx = 35;
															end;
														else
															if hx <= 35 then
																if hx == 35 then
																	hS[hW[dO]] = true;
																	hx = 36;
																end;
															else
																if hx == 36 then
																	hS[hW[D]] = true;
																	hx = 37;
																end;
															end;
														end;
													else
														if hx <= 37 then
															if hx == 37 then
																hS[hW[dc]] = true;
																hx = 38;
															end;
														else
															if hx <= 38 then
																if hx == 38 then
																	hS[hW[dc][r]] = true;
																	hx = 39;
																end;
															else
																if hx == 39 then
																	hS[hW[dc][p]] = true;
																	hx = 40;
																end;
															end;
														end;
													end;
												else
													if hx <= 42 then
														if hx <= 40 then
															if hx == 40 then
																hS[hW[dc][df]] = true;
																hx = 41;
															end;
														else
															if hx <= 41 then
																if hx == 41 then
																	hB = function(d, ...)
																			local K;
																			local o;
																			local s;
																			local U;
																			local A;
																			local k = tL.unpack or qH;
																			local function V(...)
																				return { n = m("#", ...), ... };
																			end;
																			local function C(K, o, s, U, k, ...)
																				if K < 62187.5 then
																					if K > 31712.5 then
																						if K == 60107 then
																							A = V(U, k);
																							return nil, o, s, U, k, ...;
																						end;
																					else
																						if K == 3318 then
																							s = o and #o or 0;
																							return 76435, o, s, U, k, ...;
																						end;
																					end;
																				else
																					if K > 70351.5 then
																						if K == 76435 then
																							if not d[11953363] and s <= 3 then
																								U = hV and hV(d[9653459] or 0) or {};
																								if s == 0 then
																									A = V(U);
																									return nil, o, s, U, k, ...;
																								end;
																								local K, C, b = ...;
																								local N = o[1];
																								if N < 0 then
																									U[-N] = { K };
																								else
																									U[N] = K;
																								end;
																								if s >= 2 then
																									local d = o[2];
																									if d < 0 then
																										U[-d] = { C };
																									else
																										U[d] = C;
																									end;
																								end;
																								if s == 3 then
																									local d = o[3];
																									if d < 0 then
																										U[-d] = { b };
																									else
																										U[d] = b;
																									end;
																								end;
																							else
																								local K = hI(...);
																								U = hV and hV(d[9653459] or 0) or {};
																								for d = 1, s, 1 do
																									local s = o[d];
																									local A = K[d];
																									if s < 0 then
																										U[-s] = { A };
																									else
																										U[s] = A;
																									end;
																								end;
																								k = { [-3844885] = 0 };
																								if d[11953363] then
																									local d = s + 1;
																									if K[-3844885] > s then
																										k[-3844885] = K[-3844885] - s;
																									end;
																									for o = 1, k[-3844885], 1 do
																										k[o] = K[(d + o) - 1];
																									end;
																								end;
																								K = nil;
																							end;
																							return 60107, o, s, U, k, ...;
																						end;
																					else
																						if K == 64268 then
																							o = d[14504425];
																							return 3318, o, s, U, k, ...;
																						end;
																					end;
																				end;
																			end;
																			local b = 64268;
																			while b do
																				b, K, o, s, U = C(b, K, o, s, U, ...);
																			end;
																			if A then
																				return k(A, 1, A.n);
																			end;
																		end;
																	hx = 42;
																end;
															else
																if hx == 42 then
																	hw = function(d, K, o)
																			local s;
																			local U;
																			local A = tL.unpack or qH;
																			local function k(...)
																				return { n = m("#", ...), ... };
																			end;
																			local function V(A)
																				if A < 40428 then
																					if A == 10210 then
																						U = k(s);
																						return nil;
																					end;
																				else
																					if A > 73663 then
																						if A == 76680 then
																							if dX and di then
																								s = function(...)
																										local o;
																										local U;
																										local A;
																										local k, V;
																										local C;
																										local b = tL.unpack or qH;
																										local function N(...)
																											return { n = m("#", ...), ... };
																										end;
																										local function S(o, U, A, k, V, b, ...)
																											if o < 64229.5 then
																												if 34927.5 > o then
																													if o < 8162.5 then
																														if o == 4982 then
																															k[5] = nil;
																															return 55804, U, A, k, V, b, ...;
																														end;
																													else
																														if o > 20420.5 then
																															if o == 29498 then
																																k[1] = false;
																																return 58210, U, A, k, V, b, ...;
																															end;
																														else
																															if o == 11343 then
																																U = hE();
																																return 89042, U, A, k, V, b, ...;
																															end;
																														end;
																													end;
																												else
																													if o > 48080.5 then
																														if 57007 > o then
																															if o == 55804 then
																																U[y] = A + 1;
																																return 40357, U, A, k, V, b, ...;
																															end;
																														else
																															if o == 58210 then
																																k[2] = s;
																																return 88002, U, A, k, V, b, ...;
																															end;
																														end;
																													else
																														if o == 40357 then
																															V, b = hB(d, ...);
																															return 73516, U, A, k, V, b, ...;
																														end;
																													end;
																												end;
																											else
																												if o > 88522 then
																													if o < 89333.5 then
																														if o == 89042 then
																															A = U[y];
																															return 89625, U, A, k, V, b, ...;
																														end;
																													else
																														if o > 93778.5 then
																															if o == 97932 then
																																k[4] = nil;
																																return 4982, U, A, k, V, b, ...;
																															end;
																														else
																															if o == 89625 then
																																k = U[A + 1];
																																return 70249, U, A, k, V, b, ...;
																															end;
																														end;
																													end;
																												else
																													if o < 71882.5 then
																														if o == 70249 then
																															if not k then
																																k = {};
																																U[A + 1] = k;
																															end;
																															return 29498, U, A, k, V, b, ...;
																														end;
																													else
																														if 80759 > o then
																															if o == 73516 then
																																C = N(hF(d, K, k, V, b, U, A));
																																return nil, U, A, k, V, b, ...;
																															end;
																														else
																															if o == 88002 then
																																k[3] = d;
																																return 97932, U, A, k, V, b, ...;
																															end;
																														end;
																													end;
																												end;
																											end;
																										end;
																										local B = 11343;
																										while B do
																											B, o, U, A, k, V = S(B, o, U, A, k, V, ...);
																										end;
																										if C then
																											return b(C, 1, C.n);
																										end;
																									end;
																								if o ~= hD then
																									di(s, o);
																								end;
																							else
																								s = function(...)
																										local U;
																										local A;
																										local k;
																										local V, C;
																										local b;
																										local N = tL.unpack or qH;
																										local function S(...)
																											return { n = m("#", ...), ... };
																										end;
																										local function B(U, A, k, V, C, N, ...)
																											if 47457.5 > U then
																												if 38614.5 > U then
																													if 24602 > U then
																														if U == 22274 then
																															V[5] = nil;
																															return 50202, A, k, V, C, N, ...;
																														end;
																													else
																														if U > 29767.5 then
																															if U == 32605 then
																																V[4] = nil;
																																return 22274, A, k, V, C, N, ...;
																															end;
																														else
																															if U == 26930 then
																																V[2] = s;
																																return 48877, A, k, V, C, N, ...;
																															end;
																														end;
																													end;
																												else
																													if 45062.5 > U then
																														if U == 44624 then
																															b = S(hF(d, K, V, C, N, A, k));
																															return nil, A, k, V, C, N, ...;
																														end;
																													else
																														if U > 45769.5 then
																															if U == 46038 then
																																if not V then
																																	V = {};
																																	A[k + 1] = V;
																																end;
																																return 95306, A, k, V, C, N, ...;
																															end;
																														else
																															if U == 45501 then
																																C, N = hB(d, ...);
																																return 44624, A, k, V, C, N, ...;
																															end;
																														end;
																													end;
																												end;
																											else
																												if U > 71488.5 then
																													if U < 80311 then
																														if U == 74247 then
																															A = hE();
																															return 68730, A, k, V, C, N, ...;
																														end;
																													else
																														if U > 90840.5 then
																															if U == 95306 then
																																V[1] = o;
																																return 26930, A, k, V, C, N, ...;
																															end;
																														else
																															if U == 86375 then
																																V = A[k + 1];
																																return 46038, A, k, V, C, N, ...;
																															end;
																														end;
																													end;
																												else
																													if 49539.5 > U then
																														if U == 48877 then
																															V[3] = d;
																															return 32605, A, k, V, C, N, ...;
																														end;
																													else
																														if 59466 > U then
																															if U == 50202 then
																																A[y] = k + 1;
																																return 45501, A, k, V, C, N, ...;
																															end;
																														else
																															if U == 68730 then
																																k = A[y];
																																return 86375, A, k, V, C, N, ...;
																															end;
																														end;
																													end;
																												end;
																											end;
																										end;
																										local z = 74247;
																										while z do
																											z, U, A, k, V, C = B(z, U, A, k, V, C, ...);
																										end;
																										if b then
																											return N(b, 1, b.n);
																										end;
																									end;
																							end;
																							return 70646;
																						end;
																					else
																						if A == 70646 then
																							hN[s] = d;
																							return 10210;
																						end;
																					end;
																				end;
																			end;
																			local C = 76680;
																			while C do
																				C = V(C);
																			end;
																			if U then
																				return A(U, 1, U.n);
																			end;
																		end;
																	hx = 43;
																end;
															end;
														end;
													else
														if hx <= 43 then
															if hx == 43 then
																hQ = dX and dX(1) or o or M;
																hx = 44;
															end;
														else
															if hx <= 44 then
																if hx == 44 then
																	hv = hw(d[1], {}, hQ);
																	hx = 45;
																end;
															else
																if hx == 45 then
																	return hv(...);
																end;
															end;
														end;
													end;
												end;
											end;
										end;
										if hx == 0 then
											break;
										end;
									end;
								end))(D({ {
										{ 0x25, 11953363, true },
										{ 0x8, 2, 0x5 },
										{
											0xE,
											0x1,
											5,
											0X1,
										},
										{ 21, 0X1, 0x5 },
										{ 0x23, 2, 10647625 },
										{
											34,
											8,
											32,
											0X1,
										},
										{ 33, 0X2, 0X5 },
										{ 26, 0X4, 8 },
										{
											0X25,
											0X29D0D6,
											23,
											0X1,
										},
										{ 0x8, 0X1, 0x41 },
										{ 0X8, 5, 58 },
										{
											0x25,
											4875535,
											0X3,
											1,
										},
										{ 23, 0X1, 60 },
										{ 0x7, 0x2, 2 },
										{ 0X1F, 0X14, 6 },
										{ 0x18, 1, 1 },
										{
											33,
											5,
											17,
											0X1,
										},
										{ 27, 0x1, 0x9 },
										{ 23, 0xa, s[o(K(38072), 0X1350b60D5ee)] },
										{
											34,
											1,
											25,
											1,
										},
										{
											14,
											2,
											7,
											0X1,
										},
										{ 31, 71, 0X13 },
										{ 26, 0x5, 0x7 },
										{ 0X1F, 0X6, 4 },
										{ 31, 0X16, 7 },
										{ 0XA, 0x1, 0X12 },
										{ 31, 33, 0xb },
										{ 0x17, 0xd, s[o(K(38083), 0x1ED62466C581)] },
										{ 0x17, 0XB, s[o(K(38065), 0x40E0d9FF73a)] },
										{ 37, 0X934CD3, 15 },
										{ 23, 0X5, false },
										{ 23, 0x2, 2 },
										{ 0X18, 3, 0x2 },
										{
											0XC,
											0x6,
											0X22,
											0X1,
										},
										{
											12,
											7,
											31,
											1,
										},
										{ 13, 5, 0x3 },
										{
											0X13,
											0X1,
											13,
											1,
										},
										{ 31, 5, 3 },
										{ 17, 0x3, 0X5 },
										{ 8, 0x3, 0X10 },
										{
											0x22,
											0X4,
											0xF,
											0X1,
										},
										{ 0X6, 0X1, 1 },
										{
											0X22,
											0X5,
											21,
											1,
										},
										{ 8, 0X6, 0X1B },
										{ 0XD, 1, 1 },
										{ 7, 1, 4 },
										{
											12,
											0x4,
											0xb,
											1,
										},
										{
											33,
											8,
											16,
											1,
										},
									}, {
										{
											29,
											2740438,
											0x4,
											1,
										},
										{ 29, 0x934cd3, 0X6 },
										{
											0x1d,
											8938244,
											0X21,
											1,
										},
										{ 0X2, 0X4, 0X1 },
										{ 0X18, 0x2, 7 },
										{ 22, 0x1, 0x8 },
										{ 0x14, 2, 8 },
										{ 0xb, 2, 1 },
										{
											34,
											0XA,
											0x12,
											1,
										},
										{ 30, 0X4, 41 },
										{ 0x17, 12, 15 },
										{
											33,
											0X3,
											0X1a,
											0x1,
										},
										{ 8, 0x7, 52 },
										{ 0x4, 0x2, 1 },
										{ 24, 5, 0x1 },
										{ 25, 1, 14 },
										{
											34,
											3,
											20,
											0x1,
										},
										{ 23, 0X3, 1 },
										{ 18, 0X2, 0X8 },
										{ 31, 0x45, 17 },
										{ 0x25, 0XDcc301, s[o(K(0X94F6), 18100185436026)] },
										{
											29,
											0xDD51E9,
											6,
											1,
										},
										{ 29, 0x2011a4, 17 },
										{ 0x1A, 3, 16 },
										{
											0x1D,
											0XDc4C3D,
											0x1,
											0x1,
										},
										{
											12,
											0x5,
											0x1E,
											1,
										},
										{ 31, 0x1, 0x1 },
										{ 0X8, 0x4, 58 },
										{ 12, 1, 82 },
										{ 0X17, 0Xe, 0X12 },
										{ 0x1a, 7, 0X3 },
										{ 2, 0x3, 0x2 },
										{ 0xb, 0X1, 0 },
										{
											0X25,
											0X886304,
											12,
											1,
										},
										{ 0X1A, 6, 0x7 },
										{
											0x10,
											1,
											24,
											0X1,
										},
										{
											33,
											6,
											0XE,
											0X1,
										},
										{ 0x2, 1, 1 },
										{ 0X16, 2, 0xA },
										{ 0X1c, 0X1, 0xB },
										{
											34,
											2,
											28,
											0x1,
										},
										{ 31, 4, 2 },
										{
											0X22,
											0x7,
											0X9,
											1,
										},
										{ 0x2, 2, 1 },
										{ 31, 47, 0xe },
										{ 0xf, 1, 0x5 },
										{ 0x11, 2, 0X5 },
									}, {
										{ 13, 0X2, 0x7 },
										{
											0x3,
											1,
											29,
											0X1,
										},
										{ 5, 0X1, 4 },
										{ 23, 0x8, s[o(K(0X94aC), 0X121eF5C5b59C)] },
										{ 0x1f, 0X49, 21 },
										{ 0x1D, 0XDCC301, s[o(K(0X94bA), 23361768234072)] },
										{ 0x4, 1, 0x2 },
										{ 0XC, 2, 0x7 },
										{ 0X1c, 0X2, 0XE },
										{
											12,
											3,
											8,
											0x1,
										},
										{ 0x11, 0X1, 0x6 },
										{ 17, 0X4, 1 },
										{ 20, 0X1, 14 },
										{ 0X25, 0x2011A4, 1 },
										{ 0xF, 2, 4 },
										{ 13, 4, 13 },
										{ 0X1f, 39, 12 },
										{ 1, 1, 10 },
										{
											12,
											0x8,
											19,
											0X1,
										},
										{
											0x21,
											0x4,
											2,
											0X1,
										},
										{ 0x1a, 1, 0X41 },
										{ 0X1e, 2, 0X2F },
										{ 0X1e, 3, 16 },
										{
											35,
											0x1,
											37,
											0x1,
										},
										{ 10, 0X5, 19 },
										{
											34,
											6,
											22,
											0x1,
										},
										{ 11, 4, -0x1 },
										{ 0X18, 0X4, 1 },
										{ 0X1F, 14, 5 },
										{ 30, 0x1, 47 },
										{ 13, 3, 0X2 },
										{
											0X22,
											9,
											27,
											0x1,
										},
										{ 0X17, 0X4, true },
										{ 0x24, 0X1, 0XF },
										{ 0x17, 0X7, s[o(K(0X94d0), 29044845225936)] },
										{ 0X1f, 32, 10 },
										{ 0X21, 1, 16 },
										{ 0x20, 0X1, 4 },
										{ 23, 9, s[o(K(38137), 29187114000727)] },
										{ 0x12, 1, 0X5 },
										{ 0xB, 0x3, 0 },
										{ 0xf, 0X3, 9 },
										{ 23, 0x6, s[o(K(0x94e9), 34871874653805)] },
										{ 26, 2, 5 },
										{
											34,
											0XB,
											36,
											1,
										},
										{
											0X21,
											7,
											0xA,
											0X1,
										},
										{ 21, 0X2, 0X4 },
									} }, 37, 35), Y, Y() or _ENV, H, qH or tL[s[o(K(38097), 13838833091828)]], h, Q, u, m, T, { [1] = m(s[o(K(38105), 0XdC9Eef45DdE)], ...), ... }, Uy, ...);
							end;
						end;
					end;
				end;
			end;
			if E == 0 then
				break;
			end;
		end;
	end, a = function(K)
		return function(o)
			setfenv(K[d], setmetatable(o, { __index = _G }));
			return function(...)
				return K[d](...);
			end;
		end;
	end }):a())({
	M = _G,
	L = assert,
	q = coroutine,
	w = debug,
	h = error,
	Y = getfenv,
	Q = getmetatable,
	W = ipairs,
	Z = load,
	O = loadstring,
	G = math,
	T = newproxy,
	I = next,
	X = pcall,
	m = select,
	H = setfenv,
	u = setmetatable,
	J = string,
	tL = table,
	Uy = tonumber,
	xr = tostring,
	Om = type,
	qH = unpack,
	hX = xpcall,
}))(...);