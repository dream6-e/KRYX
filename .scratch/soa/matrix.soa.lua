-- obfuscated by Prometheus0x5b
local a = newproxy();
return ((({ [a] = function(...)
		local a;
		local function p(p)
			local l;
			local d = yK.unpack or KM;
			local function C(...)
				return { n = G("#", ...), ... };
			end;
			local function P(d)
				if d == 16480 then
					l = C(a[p - 0xCF4D]);
					return nil;
				end;
			end;
			local F = 16480;
			while F do
				F = P(F);
			end;
			if l then
				return d(l, 0x1, l.n);
			end;
		end;
		local l, d;
		local C;
		local P;
		local F;
		local f;
		local D;
		local R, K;
		local function x(a)
			local p;
			local l = yK.unpack or KM;
			local function d(...)
				return { n = G("#", ...), ... };
			end;
			local function C(l)
				if l == 27425 then
					p = d(((a * 1664525 + 1013904223)) % 4294967296);
					return nil;
				end;
			end;
			local P = 0x6b21;
			while P do
				P = C(P);
			end;
			if p then
				return l(p, 0X1, p.n);
			end;
		end;
		local function S(a, p, l)
			local d;
			local C;
			local P;
			local F = yK.unpack or KM;
			local function D(...)
				return { n = G("#", ...), ... };
			end;
			local function R(d, C, F)
				if 0X12Fa5 > d then
					if d > 452045e-1 then
						if d == 62722 then
							F = {};
							return 0x16a48, C, F;
						end;
					else
						if d == 27687 then
							P = D({
									((F[1] % 262144)) * 0x2 + 0X1,
									F[0x2] % 0x40000,
									F[0x3] % 0X10000,
									((F[4] % 0x40000)) * 2 + 1,
									F[5] % 0x400,
									F[6],
									F[0X7],
								});
							return nil, C, F;
						end;
					end;
				else
					if 942975e-1 > d then
						if d == 0x16a48 then
							for a = 0x1, 7, 0x1 do
								C = x(C);
								F[a] = C;
							end;
							return 27687, C, F;
						end;
					else
						if d == 95851 then
							C = (((((f * 0X9E3779B1) % 0X100000000 + a * 40503) + p * 0x61) + l)) % 4294967296;
							return 0xF502, C, F;
						end;
					end;
				end;
			end;
			local K = 0x1766B;
			while K do
				K, d, C = R(K, d, C);
			end;
			if P then
				return F(P, 1, P.n);
			end;
		end;
		local function o(a, p)
			local l;
			local d;
			local C;
			local P = yK.unpack or KM;
			local function F(...)
				return { n = G("#", ...), ... };
			end;
			local function f(l, d, P)
				if l > 0XDb7E then
					if l < 0xf7eF then
						if l == 61110 then
							if not d then
								C = F();
								return nil, d, P;
							end;
							return 0xc846, d, P;
						end;
					else
						if 0x1128e > l then
							if l == 0x10128 then
								P = a[0x4A650F];
								return 0xe4F, d, P;
							end;
						else
							if l == 0x123f4 then
								p[2] = p[2] + d[0X1];
								return 65832, d, P;
							end;
						end;
					end;
				else
					if l < 0x1383 then
						if l == 0xe4F then
							if P then
								for a = 0x1, #P, 1 do
									o(P[a], p);
								end;
							end;
							return nil, d, P;
						end;
					else
						if l < 287985e-1 then
							if l == 0x18B7 then
								d = a[0x886304];
								return 0xEeB6, d, P;
							end;
						else
							if l == 0Xc846 then
								p[1] = p[1] + #a[14467841];
								return 0X123f4, d, P;
							end;
						end;
					end;
				end;
			end;
			local D = 0x18b7;
			while D do
				D, l, d = f(D, l, d);
			end;
			if C then
				return P(C, 0X1, C.n);
			end;
		end;
		local function v(a, C, P)
			local f;
			local x;
			local S;
			local o, U, s, c, z, B;
			local j, g, E, V, n;
			local y;
			local m;
			local r, b;
			local t, k, e;
			local A;
			local i;
			local JJ = yK.unpack or KM;
			local function Ja(...)
				return { n = G("#", ...), ... };
			end;
			local function JQ(f, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ)
				if 496135e-1 > f then
					if 0X4277 > f then
						if 13296 > f then
							if f < 86395e-1 then
								if f == 4360 then
									i = Ja(C);
									return nil, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
								end;
							else
								if f == 0X3277 then
									r = ((P[0X7] + C * 0x19919)) % 0X100000000;
									return 0xeAcB, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
								end;
							end;
						else
							if 137425e-1 > f then
								if f == 13673 then
									a[0xdCC301] = b;
									return 61534, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
								end;
							else
								if f == 13812 then
									g, E, V, n, y = P[1], P[2], P[0x3], P[0X4], P[5];
									return 42460, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
								end;
							end;
						end;
					else
						if 27360 > f then
							if 0X5538 > f then
								if f == 0x4eFa then
									o = x[0X1];
									return 58690, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
								end;
							else
								if f == 23414 then
									k, e, A = {}, {}, {};
									return 0Xe5E5, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
								end;
							end;
						else
							if f > 34787 then
								if f > 0X9dAc then
									if f == 42460 then
										m = ((P[0X6] + C * 0X1EeF)) % 4294967296;
										return 12919, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
									end;
								else
									if f == 0X957c then
										for a = 1, o, 1 do
											local C, P = {}, 0;
											for f = 1, #j, 0X1 do
												local D = j[f];
												local R, K = 0, 0X1;
												for C = 1, D[0x3], 1 do
													P = P + 0x1;
													local f, x = 24, 4;
													if C == D[0x3] then
														f, x = D[4], D[0x5];
													end;
													local o = 2 ^ f;
													local v = 0;
													for a = 0x1, x, 0x1 do
														v = v * 0x40 + F[J[d[l(p(53077), 24726305449061)]](S, t)];
														t = t + 1;
													end;
													local U = ((((m * g + r * E) + a * V) + P * y)) % 0x100000000;
													local s = U % 67108864;
													local c = ((s * s)) % 4294967296;
													m = (((c + r) + a)) % 0x100000000;
													r = (((U + m) + P)) % 0X100000000;
													R = R + ((((v - ((m * n + r)) % o)) % o)) * K;
													K = K * 0X1000000;
												end;
												for a = D[1], D[0x2], 1 do
													local p = U[a];
													local l = R % p;
													R = ((R - l)) / p;
													C[a] = l;
												end;
											end;
											k[a] = C[1] + 1;
											local f, D = C[0X2], C[0X3];
											for p = 0x1, f, 0x1 do
												local l = C[0X3 + p];
												if D % 2 == 0X1 then
													A[p][a] = z[(l - c[p]) + 0X1];
												else
													A[p][a] = l + s[p];
												end;
												D = ((D - D % 0X2)) / 2;
											end;
											local R = B[a];
											if R then
												e[a] = R;
											end;
										end;
										return 13673, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
									end;
								end;
							else
								if f == 31306 then
									x = a[8938244];
									return 56767, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
								end;
							end;
						end;
					end;
				else
					if 602095e-1 > f then
						if 587715e-1 > f then
							if f < 577285e-1 then
								if f == 0xDdBf then
									if not x then
										i = Ja(C);
										return nil, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
									end;
									return 76399, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
								end;
							else
								if f == 0xE542 then
									U, s, c, z, B, j = x[3], x[4], x[0X5], x[0x6], x[0X7], x[0X8];
									return 0X35F4, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
								end;
							end;
						else
							if f > 0xe858 then
								if f == 60107 then
									b, t = {}, 0x1;
									return 23414, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
								end;
							else
								if f == 0xE5E5 then
									b[R], b[K] = k, e;
									return 93266, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
								end;
							end;
						end;
					else
						if f > 689665e-1 then
							if 770235e-1 > f then
								if f == 0X12a6F then
									S = a[14467841];
									return 0X4eFa, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
								end;
							else
								if f > 85457 then
									if f == 0x16c52 then
										for a = 0X1, 4, 1 do
											A[a] = {};
											b[D[a]] = A[a];
										end;
										return 38268, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
									end;
								else
									if f == 0x12f50 then
										if JJ then
											for a = 0X1, #JJ, 1 do
												C = v(JJ[a], C + 0x1, P);
											end;
										end;
										return 0x1108, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
									end;
								end;
							end;
						else
							if 60923 > f then
								if f == 60312 then
									JJ = a[4875535];
									return 77648, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
								end;
							else
								if f == 61534 then
									a[0x886304] = nil;
									return 0xEB98, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, JJ;
								end;
							end;
						end;
					end;
				end;
			end;
			local Jp = 0X7A4a;
			while Jp do
				Jp, f, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A = JQ(Jp, f, x, S, o, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A);
			end;
			if i then
				return JJ(i, 1, i.n);
			end;
		end;
		local function U(a, p, l)
			local d;
			local C;
			local P;
			local F;
			local f = yK.unpack or KM;
			local function D(...)
				return { n = G("#", ...), ... };
			end;
			local function R(d, C, P, f)
				if d < 466105e-1 then
					if d < 29568 then
						if d > 203585e-1 then
							if d == 0x6277 then
								for p = 0x1, #a, 0X1 do
									local l = a[p];
									for a = 1, #l, 0x1 do
										local p = l[a];
										local d = p[3];
										if p[4] then
											d = C[d];
										end;
										C[p[0x1]][p[2]] = d;
									end;
									a[p] = nil;
								end;
								return 51892, C, P, f;
							end;
						else
							if d == 0X3C96 then
								o(P[0x1], f);
								return 59212, C, P, f;
							end;
						end;
					else
						if d > 0x92fD then
							if d == 0Xa171 then
								C = {};
								return 33929, C, P, f;
							end;
						else
							if d == 0X8489 then
								for a = 1, p, 0X1 do
									C[a] = {};
								end;
								return 0X6277, C, P, f;
							end;
						end;
					end;
				else
					if d > 0X10b43 then
						if d < 789725e-1 then
							if d == 77626 then
								f = { 0, 0 };
								return 15510, C, P, f;
							end;
						else
							if d == 0X139bF then
								F = D(P);
								return nil, C, P, f;
							end;
						end;
					else
						if 55552 > d then
							if d == 51892 then
								P = C[l];
								return 0X12f3A, C, P, f;
							end;
						else
							if d == 0Xe74c then
								v(P[0x1], 1, S(f[1], f[0X2], P[2]));
								return 80319, C, P, f;
							end;
						end;
					end;
				end;
			end;
			local K = 41329;
			while K do
				K, d, C, P = R(K, d, C, P);
			end;
			if F then
				return f(F, 0x1, F.n);
			end;
		end;
		local s = 1;
		while true do
			if s <= 0x6 then
				if s <= 0X3 then
					if s <= 1 then
						if s == 1 then
							a = {
									"Aem==",
									"S@5,B>@pk",
									"Ai531jp6GHnhQ59==",
									"Sc@<I]#Wb",
									"S4V*odmdu\'sU*ZOom03UgH\'",
									"AMHYZtBX=",
									"S#:#e1>nM2Cn!d",
									"Ss.X6GuPGBZ;9W^`+BDgh*tr0e1I8jo*]4.S;)*2\'u5DMh1U`oZec(54;99OgQqL-CXid1$NPB]`&e:KA2<]TOJ?F*PC512#M/ESh\"_V)*h)j_q7+`2i1Z9_P]a\'V^AV>sF8L;o2Q54PZM8;@nNnP_hL8Kgg\\0R;]A@:oG\\pC[T*gj@bcdW96\\<mNQ^!c[au=arIK\\lDRX)a(>qrDC\'NYef0\"uXsOKL<,X\\?9<W#YD4Ku-P_H;l/.B\";Vm!%Aa(g??IIsRZrTN2q86&g,_<5:,7F43Y4cu4SVji#e9G%b,7%\"c\\BaK\":q$Z*nhJpV^6+?Fot3\'27I32B$Tb#k6F1`-/R5r[flP+Ub((F]#VX1",
									"ApOFzDP+QBm==",
									"S\\a8T*",
									"SOj",
									"AzM/Hu3Cfx6qtpsY9LLk3mZZAmm==",
									"AXm==",
									"AgRvPb6Sf0ViN1EU6zBwh3WAmh4GpZ90ctzJ=",
									"Ata3s6AzOR8Jmvs7no8LQA+NmwM5Ox45wUCUXmsYD4OSntZUJNSFQR7RiTV/B4xmk",
									"AL9==",
									"AOzXqVa6=",
									"AiQD0eV83t86eZO2jLpvUR8UGV2+UVyOneCtSIpKXWA4AxITzPJEa57L=",
									"AQmjKmJtE49==",
									"St?BoYH_:;2F7Cn+P4",
									"SMinuc)^c",
									"A/UCu5B3Q",
									"AwIk6vsfIp0q3YyMmQ2Zq+c7EeR0QO8YBULgT/JKdM/J=",
									"S@]%_4",
									"ApOFq3p+kG1adD1I=",
									"S@;*_:`_A-@DdsW2j/rAPedHe=IR-8kolt",
									"S5+e[#gtp#",
									"AV8GQ",
									"AGzpVddFLp9==",
									"Aq7eXzHdL9c==",
									"S+Hg<4OsuIE:P;f$8XPZd*\'TaZrk_Dtr4LCt0NZ[Z%KF6R4)#_IC2B#]ImG&P^s>pY=$?UR)hB7p+rJ,6p/?!?m4`WXInQ4SW9]uF+4L:NE1pP*T)E<7(F\'slOS;mK4*.Xac+AFX\\,37i;QAJn2AcRE;1%lruHAXj\\Q#idKDCP!E\"fHg>i=6m(hHXP]K?Ku4S]H=VC9Rd+?U#b]M&,!8o1-@/:+s?ub_TJ4%V%LH#JPl<f]g,]W#89O&Hb6!<QXT&EHEt.PQCHL4E#O(O\\C,f_u03a]7^N;&i6cO&J_r<M7m5]rL:2Yn*U+kAup!A+RcbNr_uO;!o:mqP\\d,cqQ!(ZI:o!je6#l0,;(R%H1*BEog<\"89?%0*o%mIU6HjbP#<W#prmMX.67B:PL&LhW8J800GU]s]8BFITX;b=V86VZSqU+->MbNrt_*#lQ/+D#8me\'!Nps\\U)U5FD_jF:7M0e]=s1EZ]UC1?m4cF,&gQ@]KIlulh%o+Hk!2@;,j!<OsfCCV._\\E?\\7G&N.L:+b@SE_l\'+Qk[\\_sKm^UXNPmH2IB2%ER:np$%FW-aD\\=joj)Z_#UgROp_-;\"NK6Gk7&3(NXhBVL0,&*IT1SU/i13NsHQQ-YKXA(D>\"gBoB<,1H6kCh(r?OG1%X.4V/eT\"/N.A$3.r2Mik2Yk:ZRL[iQ/4sQa\\,hF>TK@^C#\"(Hk%6b;Wc5T^ffnQEn5O*in:",
									"AimLHVtwSFF87",
									"AKO2kYxsDZc==",
									"A1QlyGEQ1UL==",
									"ST2m@b:12@QOPT/X*KdhqbD\"TO_[[0!JmAOs2F2RVd+.IUobB+tbPGMe;pV%nR&Ya+Gst5V-84F#m2R/H",
									"AkB+pQeSg",
									"AfLW8l5K/rjZFuCBgsNNd170epoZHmOMaQMMccmX=",
									"SUE",
									"A6RPBfW/g",
									"ACputGUC=",
									"AexufcEKHkrFqNWSnEkDmE0vScRv8Sa0eilkVM/iC6ScbxfjWFxde9l75t8m9dvgLi58jLfNCqkwhCrzYrCHglAtczGUdgfV3TtU/bY7H6V9w3/jV+wURVkitfxD6pNlFLFAi6Lthv5pPPRV73QSApzk7FfSv4HAVgoaM73fJrS+88s8kViJRXCDfleVWQ/G6UWx6jqd50RW+koRAmeCfvnys44At7KT4",
									"ScVk@2",
									"AkL==",
									"AaBAn",
									"AmZB43iT=",
									"Asc==",
									"S)nds;7gTQ1M#I",
									"AsWoN4m==",
									"A/GfeFHKHqC853s02pQpPsX3KDw4KGzjFrQTAEoPOI4Sbwi6Yb0vAj4wcwS7PQeF1C6J=",
									"Ag/+aoPg5cISHuOoJVxP0ggDGJUICmKV9K22zpfNEetSqH5RTl0Dv/eJU",
									"Ae9==",
									"S+\"(t_Bn",
									"SHoYrERe#N]qX+/o[3Bf.^0>)8K72<8)H;]Y+%J9!#]YjV];n6i[\\0X\"3)\\^pkT/9",
									"A",
									"SkM87in]f",
									"A0aEtdSFy",
									"A4484u1kf0sL=",
									"AXM9KKOgDsZc=",
									"ArcA=",
									"S%1L_+",
									"SXZd^;EJBDOIJQ4g3M>>5J(sN",
									"AqL==",
									"AWtr1gsEi9hmh",
									"S@dYNS",
									"S.u8Z",
									"AUSWo+gVY",
									"Ax2BYg2c=",
									"S@`Gbr",
									"S-QrF.;i@",
									"SM+<dV",
									"Aq8VzxJb=",
									"Sd\\QuhY#U",
									"Awc==",
									"S(8k%D%h",
									"AoLRryOUmGVbZjyMoZ2rIvL==",
									"A4c==",
									"A3P5vDET=",
									"SU3=\"6\'e!",
									"AAX6DYOlBXlLfpdTHDjJ=",
									"SC7",
									"S1-uIf",
									"AzC9oOYKFNhx=",
									"AanGe",
									"A2z3gnQqwfXcK0LJgkZie4S1WBIn8cVb=",
									"AJfMh6DEb",
									"S0,",
									"AwALNfXRg",
								};
							s = 2;
						end;
					else
						if s <= 0X2 then
							if s == 2 then
								for p, l in I({ { 0x1, 87 }, { 1, 0xE }, { 0xf, 0x57 } }) do
									while l[1] < l[2] do
										a[l[0x1]], a[l[0x2]], l[0x1], l[2] = a[l[0X2]], a[l[1]], l[1] + 1, l[0X2] - 1;
									end;
								end;
								s = 0x3;
							end;
						else
							if s == 0x3 then
								do
									local p = J.char;
									local l = ow;
									local d = q.floor;
									local C = J.sub;
									local P = {
											U = 0X31,
											E = 0X2A,
											["-"] = 3,
											O = 8,
											q = 0X4D,
											["<"] = 0x26,
											["`"] = 4,
											M = 22,
											r = 53,
											["\'"] = 0x5,
											H = 52,
											I = 65,
											B = 0x15,
											C = 0X4C,
											["7"] = 41,
											t = 0X1d,
											T = 66,
											["?"] = 0X40,
											s = 32,
											["."] = 0x21,
											u = 0X3D,
											X = 46,
											A = 57,
											g = 0X30,
											F = 73,
											["0"] = 0XE,
											["*"] = 0x22,
											["@"] = 0x1f,
											["["] = 0X28,
											a = 19,
											P = 0X44,
											Q = 0x2d,
											D = 0X10,
											b = 0x24,
											i = 0x1E,
											["/"] = 17,
											G = 0X3B,
											p = 0x1b,
											S = 0X4A,
											N = 0X19,
											n = 72,
											[")"] = 9,
											["$"] = 0x52,
											["("] = 13,
											Y = 60,
											j = 2,
											["#"] = 20,
											h = 54,
											[">"] = 79,
											["8"] = 0x2C,
											k = 26,
											e = 0x2b,
											K = 69,
											["3"] = 0,
											R = 0XF,
											[":"] = 24,
											["+"] = 63,
											Z = 50,
											l = 0X53,
											m = 0X38,
											["&"] = 70,
											["]"] = 0x37,
											L = 28,
											f = 0X4b,
											["^"] = 0xC,
											[","] = 39,
											["2"] = 0X23,
											["%"] = 0x12,
											["5"] = 0x51,
											["9"] = 0X54,
											["="] = 1,
											_ = 6,
											["\""] = 0x3e,
											o = 23,
											d = 80,
											W = 7,
											J = 47,
											["4"] = 11,
											["6"] = 0x25,
											c = 71,
											[";"] = 0X4E,
											["\\"] = 0x33,
											["1"] = 0xa,
											V = 58,
											["!"] = 67,
										};
									local F = a;
									local f = yK.concat;
									local D = J.len;
									local R = {
											y = 0X7,
											j = 56,
											m = 0,
											H = 0x2,
											L = 16,
											["+"] = 17,
											c = 32,
											R = 21,
											B = 0x1e,
											r = 60,
											k = 0x21,
											P = 38,
											["4"] = 15,
											W = 62,
											G = 29,
											t = 0X36,
											I = 0x14,
											["3"] = 0X19,
											X = 0x4,
											D = 0x1b,
											["2"] = 1,
											["6"] = 0X24,
											z = 41,
											p = 0X17,
											N = 0x3b,
											["5"] = 0X31,
											f = 51,
											A = 0X2C,
											K = 0x3,
											M = 26,
											Z = 35,
											w = 0X2B,
											["/"] = 19,
											Q = 0x25,
											o = 10,
											["8"] = 39,
											s = 0X2A,
											x = 40,
											i = 0x12,
											Y = 31,
											h = 13,
											a = 0x5,
											l = 46,
											T = 0x8,
											["7"] = 0XE,
											J = 28,
											e = 22,
											g = 52,
											["0"] = 11,
											d = 34,
											v = 47,
											["9"] = 48,
											u = 0X3F,
											F = 61,
											n = 50,
											b = 12,
											C = 24,
											V = 0x9,
											S = 0x39,
											q = 0X2D,
											["1"] = 0X6,
											O = 0x35,
											E = 0x37,
											U = 58,
										};
									local K = yK.insert;
									for a = 1, #F, 0X1 do
										local x = F[a];
										if l(x) == "string" then
											local l = C(x, 0x1, 0x1);
											if l == "A" then
												x = C(x, 2);
												local l = D(x);
												local P = {};
												local S = 0x1;
												local o = 0;
												local v = 0;
												while S <= l do
													local a = C(x, S, S);
													local F = R[a];
													if F then
														o = o + F * (64 ^ ((3 - v)));
														v = v + 0x1;
														if v == 0X4 then
															v = 0;
															local a = d(o / 65536);
															local l = d((o % 65536) / 0X100);
															local C = o % 256;
															K(P, p(a, l, C));
															o = 0;
														end;
													elseif a == "=" then
														K(P, p(d(o / 0x10000)));
														if S >= l or C(x, S + 1, S + 1) ~= "=" then
															K(P, p(d((o % 0X10000) / 256)));
														end;
														break;
													end;
													S = S + 0x1;
												end;
												F[a] = f(P);
											elseif l == "S" then
												x = C(x, 0X2);
												local l = D(x);
												local R = {};
												local S = 1;
												while S <= l do
													local a = (l - S) + 1;
													local F = a >= 5 and 0x5 or a;
													local f = 0;
													local D = F > 1;
													for a = 0, 0x4, 1 do
														local p;
														if a < F then
															local l = C(x, S + a, S + a);
															p = P[l];
															if not p then
																D = false;
																break;
															end;
														else
															p = 0X54;
														end;
														f = f * 85 + p;
													end;
													if D then
														local a = d(f / 16777216) % 256;
														local l = d(f / 65536) % 0X100;
														local C = d(f / 256) % 0X100;
														local P = f % 256;
														if F == 0x5 then
															K(R, p(a, l, C, P));
														elseif F == 0x4 then
															K(R, p(a, l, C));
														elseif F == 3 then
															K(R, p(a, l));
														elseif F == 0x2 then
															K(R, p(a));
														end;
													end;
													S = S + F;
												end;
												F[a] = f(R);
											end;
										end;
									end;
								end;
								s = 4;
							end;
						end;
					end;
				else
					if s <= 0x4 then
						if s == 4 then
							do
								local a = 0X2;
								local C = J[p(0xCf9b)];
								local P = H({}, { [p(53092)] = function(a, l)
											local d;
											local C;
											local P = yK.unpack or KM;
											local function F(...)
												return { n = G("#", ...), ... };
											end;
											local function f(d, P)
												if 544495e-1 > d then
													if d == 0Xcac4 then
														a[l] = P;
														return 0x16E0b, P;
													end;
												else
													if 75349 > d then
														if d == 0xde9F then
															P = J[p(0XCF9b)](l - 1);
															return 51908, P;
														end;
													else
														if d == 0x16E0b then
															C = F(P);
															return nil, P;
														end;
													end;
												end;
											end;
											local D = 0xDE9f;
											while D do
												D, d = f(D, d);
											end;
											if C then
												return P(C, 0x1, C.n);
											end;
										end });
								local F = q[p(53073)];
								local f = 0;
								local D = {};
								local function R()
									local p;
									local l;
									local d;
									local C = yK.unpack or KM;
									local function P(...)
										return { n = G("#", ...), ... };
									end;
									local function R(p, l, C)
										if p < 214355e-1 then
											if p < 12875 then
												if p == 7364 then
													l = #D;
													return 61032, l, C;
												end;
											else
												if p == 18386 then
													D[l] = nil;
													return 0Xaf96, l, C;
												end;
											end;
										else
											if 347175e-1 > p then
												if p == 24485 then
													if #D == 0 then
														f = ((f * 117 + 0XF39985B6c41)) % 0x200000000000;
														repeat
															a = (a * 0x82) % 0X101;
														until a ~= 0X1;
														local p = a % 32;
														local l = 0XD - ((a - p)) / 32;
														local d = (F(f / 0x2 ^ l) % 0x100000000) / 2 ^ p;
														local C = F((d % 1) * 0x100000000) + F(d);
														local P = C % 0x10000;
														local R = ((C - P)) / 0X10000;
														D = {
																P % 256,
																((P - P % 256)) / 0x100,
																R % 0X100,
																((R - R % 0x100)) / 256,
															};
													end;
													return 7364, l, C;
												end;
											else
												if p > 52991 then
													if p == 0xee68 then
														C = D[l];
														return 0x47D2, l, C;
													end;
												else
													if p == 44950 then
														d = P(C);
														return nil, l, C;
													end;
												end;
											end;
										end;
									end;
									local K = 0x5fa5;
									while K do
										K, p, l = R(K, p, l);
									end;
									if d then
										return C(d, 0X1, d.n);
									end;
								end;
								local K = {};
								d = H({}, { [p(0xCf64)] = K, [p(0xCF74)] = nil });
								function l(l, d)
									local C;
									local F;
									local x = yK.unpack or KM;
									local function S(...)
										return { n = G("#", ...), ... };
									end;
									local function o(C, x)
										if 26582 > C then
											if C == 0X237f then
												if (x[d]) then
													F = S(d);
													return nil, x;
												else
													D = {};
													local C = P;
													f = d % 35184372088832;
													a = d % 0xFf + 2;
													local F = #l;
													local K = {};
													local S = 85;
													local o = J[p(0xCf73)];
													for a = 1, F, 0X1 do
														S = (((o(l, a) + R()) + S)) % 256;
														K[a] = C[S + 1];
													end;
													x[d] = yK[p(0xCF5d)](K);
												end;
												return 53932, x;
											end;
										else
											if C > 490045e-1 then
												if C == 0XD2Ac then
													F = S(d);
													return nil, x;
												end;
											else
												if C == 0XaC2d then
													x = K;
													return 0X237f, x;
												end;
											end;
										end;
									end;
									local v = 0xAC2d;
									while v do
										v, C = o(v, C);
									end;
									if F then
										return x(F, 1, F.n);
									end;
								end;
							end;
							s = 5;
						end;
					else
						if s <= 5 then
							if s == 0x5 then
								C = {
										d[l(p(53105), 33659298898779)],
										d[l(p(53151), 0x1350b60d5Ee)],
										d[l(p(53112), 0X1ed62466c581)],
										d[l(p(53074), 0x40E0D9fF73A)],
										d[l(p(53153), 18100185436026)],
										d[l(p(53115), 0X121EF5C5b59C)],
										d[l(p(0XCf54), 0x153f55E59C58)],
										d[l(p(0XcF5B), 0x1a6A87aEa7D0)],
										d[l(p(0XCf99), 0X1A8Ba78fe157)],
										d[l(p(53096), 34871874653805)],
										d[l(p(0XCf97), 13838833091828)],
										d[l(p(53156), 0xDc9eeF45ddE)],
										d[l(p(0xCF8a), 35094917636247)],
										d[l(p(53131), 5842407991857)],
										d[l(p(53087), 3679509229185)],
										d[l(p(53146), 0X1F1F1Fa73C00)],
										d[l(p(53137), 33381614149335)],
										d[l(p(53072), 12592720071573)],
										d[l(p(53121), 13890510693180)],
										d[l(p(0xCF9c), 0xC91C0AC38c9)],
										d[l(p(0XcF77), 12069066788091)],
										d[l(p(0xcf98), 7662865444827)],
										d[l(p(53140), 0x1ab80d97a285)],
										d[l(p(53120), 0x1071c2b846e9)],
										d[l(p(0Xcf6A), 1011923368583)],
										d[l(p(53139), 0X1caD606853b0)],
										d[l(p(0xCf6f), 0X1DF89EbE8b07)],
										d[l(p(53136), 0x6ba592a17D7)],
										d[l(p(53134), 16966100984725)],
										d[l(p(53142), 10052910634227)],
										d[l(p(53095), 30433424102071)],
										d[l(p(53088), 22301577778674)],
										d[l(p(0Xcf65), 0X3a8E14823e7)],
										d[l(p(53135), 0x128528c7d0A5)],
										d[l(p(0XCF53), 11347399098827)],
										d[l(p(53071), 0xa2a2C5Ae4E7)],
										d[l(p(0XCf7F), 0x1cb56669DC84)],
										d[l(p(0xcF6B), 7584815436694)],
										d[l(p(53094), 0x18E275314663)],
										d[l(p(0xcf5c), 0xDdb706Ca3Ec)],
										d[l(p(53080), 0X126130387cC8)],
										d[l(p(0XCf87), 0x6f37815A296)],
										d[l(p(0xcf62), 27040037733099)],
										d[l(p(53122), 0X186Fc164BF20)],
										d[l(p(0xCf89), 10967594153568)],
										d[l(p(53110), 23989982796773)],
										d[l(p(0XCf79), 0X1D9c3ba07Dc4)],
										d[l(p(0XcF5E), 30090806688659)],
										d[l(p(0XCF85), 19181687701822)],
										d[l(p(0xCfA2), 242746360382)],
										d[l(p(53117), 14897640154763)],
										d[l(p(0XCf7c), 34820442825023)],
										d[l(p(0xcF83), 0X91BF8739536)],
										d[l(p(53138), 34627750759372)],
										d[l(p(0xCF61), 21189595244836)],
										d[l(p(53081), 31266730705562)],
										d[l(p(53132), 0Xe7f7A34Fd3F)],
										d[l(p(0Xcf86), 0x1b4700B61716)],
										d[l(p(0XcF8d), 8409051281178)],
										d[l(p(0xcf6D), 0xbb9d436bA19)],
										d[l(p(0XCf9E), 0X4f0e0055734)],
										d[l(p(0xCF6e), 0XFfd4A223A19)],
										d[l(p(0Xcf69), 21146982589348)],
										d[l(p(53104), 0X1Caf186Fa397)],
										d[l(p(53109), 10609256368747)],
										d[l(p(53141), 0x1E828643730a)],
										d[l(p(0xcf72), 19624873903071)],
										d[l(p(0xCF4E), 0x9ad1703B20F)],
									};
								s = 6;
							end;
						else
							if s == 0x6 then
								P = d[l(p(53118), 28980268449140)];
								s = 0X7;
							end;
						end;
					end;
				end;
			else
				if s <= 0X9 then
					if s <= 7 then
						if s == 7 then
							F = {};
							s = 8;
						end;
					else
						if s <= 0X8 then
							if s == 8 then
								f = 0;
								s = 0X9;
							end;
						else
							if s == 0x9 then
								for a = 1, 0X40, 0x1 do
									local p = P:byte(a);
									F[p] = a - 1;
									f = f + p;
								end;
								s = 0xA;
							end;
						end;
					end;
				else
					if s <= 10 then
						if s == 0XA then
							D = {
									7523420,
									8466996,
									0X3b7c05,
									10670481,
								};
							s = 0xB;
						end;
					else
						if s <= 11 then
							if s == 0XB then
								R, K = 5252006, 0XD7B2Fd;
								s = 12;
							end;
						else
							if s == 0xc then
								return ((function(a, p, l, d, P, F, f, D, R, K, x, S, ...)
									local o;
									local v, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, i, JJ, Ja, JQ, Jp, Jl, JX, Jd, JC, JP, JF, Jq, Jf, JD, JL, JW, JR, JH, JT, Jh, JO, JK, JZ, Jx, JS, JI, Jo, Jv, Jw, JU, Js, Jc, Jz, JY, JB, Jj, Jg, JE, Ju, JV, Jn, Jy, JG, Jm, Jr, Jb, JN, Jt, Jk;
									local Je, JA;
									local Ji;
									local JM;
									local aJ, aa;
									local aQ, ap;
									local al, aX;
									local ad;
									local aC;
									local aP;
									local aF;
									local aq;
									local af;
									local aD;
									local aL;
									local aW;
									local function aR(...)
										local a;
										local p = yK.unpack or KM;
										local function l(...)
											return { n = G("#", ...), ... };
										end;
										local function d(p, ...)
											if p == 56180 then
												a = l({ [-3844885] = aQ(j, ...), ... });
												return nil, ...;
											end;
										end;
										local C = 56180;
										while C do
											C = d(C, ...);
										end;
										if a then
											return p(a, 1, a.n);
										end;
									end;
									local aH;
									local aT;
									local ah;
									local aO;
									local aK;
									local aZ;
									local ax;
									local aS;
									local function aI(a)
										local function p(p)
											if p == 35997 then
												aa(Ja .. aC(a), 0);
												return nil;
											end;
										end;
										local l = 35997;
										while l do
											l = p(l);
										end;
									end;
									local function ao()
										local a;
										local p;
										local l;
										local d = yK.unpack or KM;
										local function C(...)
											return { n = G("#", ...), ... };
										end;
										local function P(a, p, d)
											if a < 87501.5 then
												if a < 57710.5 then
													if a == 31960 then
														if not p then
															l = C(aO);
															return nil, p, d;
														end;
														return 91542, p, d;
													end;
												else
													if a == 83461 then
														if not d then
															d = { [V] = 0, [n] = 0 };
															aK[p] = d;
														end;
														return 96287, p, d;
													end;
												end;
											else
												if a > 93914.5 then
													if a > 96639 then
														if a == 96991 then
															p = af and af();
															return 31960, p, d;
														end;
													else
														if a == 96287 then
															l = C(d);
															return nil, p, d;
														end;
													end;
												else
													if a == 91542 then
														d = aK[p];
														return 83461, p, d;
													end;
												end;
											end;
										end;
										local F = 96991;
										while F do
											F, a, p = P(F, a, p);
										end;
										if l then
											return d(l, 1, l.n);
										end;
									end;
									local function av(a, p)
										local l;
										local d;
										local C = yK.unpack or KM;
										local function P(...)
											return { n = G("#", ...), ... };
										end;
										local function F(l, C)
											if 35920.5 > l then
												if l > 15539 then
													if l == 19912 then
														C = (a[V] - p) + 1;
														return 11166, C;
													end;
												else
													if l == 11166 then
														if C < 1 then
															d = P(nil);
															return nil, C;
														end;
														return 77042, C;
													end;
												end;
											else
												if l > 64485.5 then
													if l == 77042 then
														d = P(a[C]);
														return nil, C;
													end;
												else
													if l == 51929 then
														if p == 0 then
															d = P(nil);
															return nil, C;
														end;
														return 19912, C;
													end;
												end;
											end;
										end;
										local f = 51929;
										while f do
											f, l = F(f, l);
										end;
										if d then
											return C(d, 1, d.n);
										end;
									end;
									local function aw(a, p)
										local l;
										local d;
										local C = yK.unpack or KM;
										local function P(...)
											return { n = G("#", ...), ... };
										end;
										local function F(l, C)
											if 75187.5 > l then
												if l < 62310.5 then
													if l == 50378 then
														if Je then
															d = P(Je(p + 1));
															return nil, C;
														end;
														return nil, C;
													end;
												else
													if l == 74243 then
														if p == 0 then
															d = P(aZ);
															return nil, C;
														end;
														return 76132, C;
													end;
												end;
											else
												if l < 87725 then
													if l == 76132 then
														C = av(a, p);
														return 99318, C;
													end;
												else
													if l == 99318 then
														if C then
															if not C[1] and (Je and C[2]) then
																C[1] = Je(C[2]);
															end;
															d = P(C[1]);
															return nil, C;
														end;
														return 50378, C;
													end;
												end;
											end;
										end;
										local f = 74243;
										while f do
											f, l = F(f, l);
										end;
										if d then
											return C(d, 1, d.n);
										end;
									end;
									local function aU(a, p, ...)
										local l;
										local function d(d, C)
											local P;
											local F;
											local f = yK.unpack or KM;
											local function D(...)
												return { n = G("#", ...), ... };
											end;
											local function R(P, f)
												if P > 25335.5 then
													if P > 35689 then
														if P == 36438 then
															f = p(d, C);
															return 34940, f;
														end;
													else
														if P == 34940 then
															if #a ~= l then
																aa(Jp, 2);
															end;
															return 15731, f;
														end;
													end;
												else
													if P == 15731 then
														F = D(f);
														return nil, f;
													end;
												end;
											end;
											local K = 36438;
											while K do
												K, P = R(K, P);
											end;
											if F then
												return f(F, 1, F.n);
											end;
										end;
										local C;
										local P = yK.unpack or KM;
										local function F(...)
											return { n = G("#", ...), ... };
										end;
										local function f(P, ...)
											if P > 40899 then
												if 63484 > P then
													if P == 46931 then
														C = F(aP(a, d, ...));
														return nil, ...;
													end;
												else
													if P == 80037 then
														l = #a;
														return 46931, ...;
													end;
												end;
											else
												if P > 18865 then
													if P == 34867 then
														if ow(p) ~= JQ then
															C = F(aP(a, p, ...));
															return nil, ...;
														end;
														return 80037, ...;
													end;
												else
													if P == 2863 then
														if p == nil then
															C = F(aP(a, ...));
															return nil, ...;
														end;
														return 34867, ...;
													end;
												end;
											end;
										end;
										local D = 2863;
										while D do
											D = f(D, ...);
										end;
										if C then
											return P(C, 1, C.n);
										end;
									end;
									local function as(a)
										local p;
										local l;
										local d;
										local C;
										local P;
										local F = yK.unpack or KM;
										local function f(...)
											return { n = G("#", ...), ... };
										end;
										local function D(p, l, d, C, F)
											if p > 36360.5 then
												if 46470.5 > p then
													if p > 44183 then
														if p == 45763 then
															C = av(l, 1);
															return 61757, l, d, C, F;
														end;
													else
														if p == 42603 then
															if ow(a) == JQ then
																if Je then
																	P = f(Je(a));
																	return nil, l, d, C, F;
																end;
																P = f(nil);
																return nil, l, d, C, F;
															end;
															return 24108, l, d, C, F;
														end;
													end;
												else
													if p > 54467.5 then
														if p == 61757 then
															F = C and C[5] or 0;
															return 47178, l, d, C, F;
														end;
													else
														if p == 47178 then
															if F == 0 and (l[V] > 0 and d > l[V]) then
																P = f(aa(Jl, 2));
																return nil, l, d, C, F;
															end;
															return 19679, l, d, C, F;
														end;
													end;
												end;
											else
												if 24080 > p then
													if 21865.5 > p then
														if p == 19679 then
															if F > 0 then
																if d <= F then
																	P = f(Je(d + 1));
																	return nil, l, d, C, F;
																end;
																local a = av(l, d - F);
																if a then
																	if not a[1] and (Je and a[2]) then
																		a[1] = Je(a[2]);
																	end;
																	P = f(a[1]);
																	return nil, l, d, C, F;
																end;
																P = f(Je(d + 1));
																return nil, l, d, C, F;
															end;
															return 30118, l, d, C, F;
														end;
													else
														if p == 24052 then
															d = aJ(a) or 1;
															return 45763, l, d, C, F;
														end;
													end;
												else
													if p < 27113 then
														if p == 24108 then
															l = ao();
															return 24052, l, d, C, F;
														end;
													else
														if p == 30118 then
															P = f(aw(l, d));
															return nil, l, d, C, F;
														end;
													end;
												end;
											end;
										end;
										local R = 42603;
										while R do
											R, p, l, d, C = D(R, p, l, d, C);
										end;
										if P then
											return F(P, 1, P.n);
										end;
									end;
									local function ac(a, p)
										local l;
										local d;
										local C = yK.unpack or KM;
										local function P(...)
											return { n = G("#", ...), ... };
										end;
										local function F(l, C)
											if l > 65883.5 then
												if l < 79279.5 then
													if l == 78018 then
														d = P(a);
														return nil, C;
													end;
												else
													if l < 89039.5 then
														if l == 80541 then
															if aT[a] then
																aa(JC, 2);
															end;
															return 16895, C;
														end;
													else
														if l == 97538 then
															if ow(a) == JX then
																local l = av(C, 1);
																local F = l and l[5] or 0;
																if F > 0 then
																	if a <= F then
																		d = P(JA(a + 1, p));
																		return nil, C;
																	end;
																	a = a - F;
																end;
																if a == 0 then
																	aZ = p;
																	d = P();
																	return nil, C;
																end;
																local f = av(C, a);
																if f then
																	f[1] = p;
																	if JA and f[2] then
																		JA(f[2], p);
																	end;
																	d = P(f[2]);
																	return nil, C;
																end;
																if JA then
																	d = P(JA(a + 1, p));
																	return nil, C;
																end;
																aa(Jd, 2);
															end;
															return 80541, C;
														end;
													end;
												end;
											else
												if 26808.5 > l then
													if l == 16895 then
														if JA then
															JA(a, p);
														end;
														return 36722, C;
													end;
												else
													if l < 45235.5 then
														if l == 36722 then
															for l = 1, C[V], 1 do
																if C[l][2] == a then
																	C[l][1] = p;
																end;
															end;
															return 78018, C;
														end;
													else
														if l == 53749 then
															C = ao();
															return 97538, C;
														end;
													end;
												end;
											end;
										end;
										local f = 53749;
										while f do
											f, l = F(f, l);
										end;
										if d then
											return C(d, 1, d.n);
										end;
									end;
									local function az(a, p)
										local l, d;
										local C;
										local P = yK.unpack or KM;
										local function F(...)
											return { n = G("#", ...), ... };
										end;
										local function f(l, d, P)
											if l < 63536 then
												if l == 61746 then
													d, P = aq(a, p);
													return 65326, d, P;
												end;
											else
												if l > 72811 then
													if l == 80296 then
														C = F(d, P);
														return nil, d, P;
													end;
												else
													if l == 65326 then
														if d and JA then
															JA(d, aZ);
														end;
														return 80296, d, P;
													end;
												end;
											end;
										end;
										local D = 61746;
										while D do
											D, l, d = f(D, l, d);
										end;
										if C then
											return P(C, 1, C.n);
										end;
									end;
									local function aY(a, p)
										local l;
										local d;
										local C;
										local P;
										local F;
										local f;
										local D = yK.unpack or KM;
										local function R(...)
											return { n = G("#", ...), ... };
										end;
										local function K(l, d, C, P, F, D)
											if l < 33870.5 then
												if 9845.5 > l then
													if l < 6405 then
														if l == 5628 then
															F = aJ(p) or 1;
															return 20579, d, C, P, F, D;
														end;
													else
														if l == 7182 then
															if ow(a) ~= b then
																f = R(aa(a, p));
																return nil, d, C, P, F, D;
															end;
															return 77708, d, C, P, F, D;
														end;
													end;
												else
													if l > 15178 then
														if 19213 > l then
															if l == 17847 then
																P = C and C[5] or 0;
																return 5628, d, C, P, F, D;
															end;
														else
															if l == 20579 then
																if F == 0 then
																	f = R(aa(a, 0));
																	return nil, d, C, P, F, D;
																end;
																return 47162, d, C, P, F, D;
															end;
														end;
													else
														if l == 12509 then
															C = av(d, 1);
															return 17847, d, C, P, F, D;
														end;
													end;
												end;
											else
												if 54237.5 > l then
													if l < 47339 then
														if l == 47162 then
															if P > 0 then
																f = R(aa(a, F));
																return nil, d, C, P, F, D;
															end;
															return 47516, d, C, P, F, D;
														end;
													else
														if l == 47516 then
															D = av(d, F);
															return 60959, d, C, P, F, D;
														end;
													end;
												else
													if l > 69333.5 then
														if 83543 > l then
															if l == 77708 then
																d = ao();
																return 12509, d, C, P, F, D;
															end;
														else
															if l == 89378 then
																f = R(aa(a, F));
																return nil, d, C, P, F, D;
															end;
														end;
													else
														if l == 60959 then
															if D then
																local p = D[4] or (D[3] and D[3][2101668]) or 0;
																f = R(aa(((ax or JP)) .. (e .. (p .. (JF .. a))), 0));
																return nil, d, C, P, F, D;
															end;
															return 89378, d, C, P, F, D;
														end;
													end;
												end;
											end;
										end;
										local x = 7182;
										while x do
											x, l, d, C, P, F = K(x, l, d, C, P, F);
										end;
										if f then
											return D(f, 1, f.n);
										end;
									end;
									local function aB(...)
										local a;
										local p;
										local l;
										local d;
										local C;
										local P;
										local F;
										local f = yK.unpack or KM;
										local function D(...)
											return { n = G("#", ...), ... };
										end;
										local function R(a, p, l, d, C, P, f, ...)
											if 37429.5 > a then
												if a < 31236 then
													if 16032 > a then
														if a == 2903 then
															p = aQ(j, ...);
															return 29161, p, l, d, C, P, f, ...;
														end;
													else
														if a == 29161 then
															if p == 0 then
																F = D(aa(Jq, 2));
																return nil, p, l, d, C, P, f, ...;
															end;
															return 35459, p, l, d, C, P, f, ...;
														end;
													end;
												else
													if a > 34229 then
														if 35303 > a then
															if a == 35147 then
																C = av(d, 1);
																return 90092, p, l, d, C, P, f, ...;
															end;
														else
															if a == 35459 then
																l = ...;
																return 94490, p, l, d, C, P, f, ...;
															end;
														end;
													else
														if a == 33311 then
															if ow(f) == b then
																F = D(aa(((ax or JP)) .. (e .. (P .. (JF .. f))), 0));
																return nil, p, l, d, C, P, f, ...;
															end;
															return 47909, p, l, d, C, P, f, ...;
														end;
													end;
												end;
											else
												if a < 57530 then
													if 43654.5 > a then
														if a == 39400 then
															d = ao();
															return 35147, p, l, d, C, P, f, ...;
														end;
													else
														if a == 47909 then
															F = D(aa(f, 0));
															return nil, p, l, d, C, P, f, ...;
														end;
													end;
												else
													if a < 78621.5 then
														if a == 67151 then
															f = p > 1 and aQ(2, ...) or Jf;
															return 33311, p, l, d, C, P, f, ...;
														end;
													else
														if a > 92291 then
															if a == 94490 then
																if l then
																	F = D(...);
																	return nil, p, l, d, C, P, f, ...;
																end;
																return 39400, p, l, d, C, P, f, ...;
															end;
														else
															if a == 90092 then
																P = C and C[4] or 0;
																return 67151, p, l, d, C, P, f, ...;
															end;
														end;
													end;
												end;
											end;
										end;
										local K = 2903;
										while K do
											K, a, p, l, d, C, P = R(K, a, p, l, d, C, P, ...);
										end;
										if F then
											return f(F, 1, F.n);
										end;
									end;
									local function aj(a, ...)
										local p;
										local l;
										local d;
										local C;
										local P;
										local F = yK.unpack or KM;
										local function f(...)
											return { n = G("#", ...), ... };
										end;
										local function D(p, l, d, C, F, ...)
											if 80180 > p then
												if p < 29465.5 then
													if p == 4393 then
														l = ao();
														return 89502, l, d, C, F, ...;
													end;
												else
													if p > 64092 then
														if p == 73646 then
															if not F[1] then
																for a = d + 1, l[V], 1 do
																	l[a] = nil;
																end;
																l[V] = d;
																l[n] = C;
															end;
															return 86714, l, d, C, F, ...;
														end;
													else
														if p == 54538 then
															F = aR(al(a, ...));
															return 73646, l, d, C, F, ...;
														end;
													end;
												end;
											else
												if 88108 > p then
													if p == 86714 then
														P = f(Ji(F, 1, F[-3844885]));
														return nil, l, d, C, F, ...;
													end;
												else
													if 92166.5 > p then
														if p == 89502 then
															d = l[V];
															return 94831, l, d, C, F, ...;
														end;
													else
														if p == 94831 then
															C = l[n];
															return 54538, l, d, C, F, ...;
														end;
													end;
												end;
											end;
										end;
										local R = 4393;
										while R do
											R, p, l, d, C = D(R, p, l, d, C, ...);
										end;
										if P then
											return F(P, 1, P.n);
										end;
									end;
									local function ag(a, p, ...)
										local l;
										local d;
										local C;
										local P;
										local F;
										local f = yK.unpack or KM;
										local function D(...)
											return { n = G("#", ...), ... };
										end;
										local function R(l, d, C, P, f, ...)
											if l < 46811 then
												if l < 26631.5 then
													if l == 16680 then
														d = ao();
														return 45783, d, C, P, f, ...;
													end;
												else
													if l > 41183 then
														if l == 45783 then
															C = d[V];
															return 91775, d, C, P, f, ...;
														end;
													else
														if l == 36583 then
															f = aR(aX(a, p, ...));
															return 88199, d, C, P, f, ...;
														end;
													end;
												end;
											else
												if l < 68019 then
													if l == 47839 then
														F = D(Ji(f, 1, f[-3844885]));
														return nil, d, C, P, f, ...;
													end;
												else
													if 89987 > l then
														if l == 88199 then
															if not f[1] then
																for a = C + 1, d[V], 1 do
																	d[a] = nil;
																end;
																d[V] = C;
																d[n] = P;
															end;
															return 47839, d, C, P, f, ...;
														end;
													else
														if l == 91775 then
															P = d[n];
															return 36583, d, C, P, f, ...;
														end;
													end;
												end;
											end;
										end;
										local K = 16680;
										while K do
											K, l, d, C, P = R(K, l, d, C, P, ...);
										end;
										if F then
											return f(F, 1, F.n);
										end;
									end;
									local function au(a)
										local p;
										local l;
										local d = yK.unpack or KM;
										local function C(...)
											return { n = G("#", ...), ... };
										end;
										local function P(p, d)
											if p > 13028 then
												if 41674 > p then
													if p == 16959 then
														for p = 1, #a, 1 do
															local l = a:sub(p, p);
															if not J[JD](JL, l, 1, true) then
																aa(JW, 2);
															end;
															if d[l] then
																aa(JR, 2);
															end;
															d[l] = true;
														end;
														return nil, d;
													end;
												else
													if p == 66389 then
														d = {};
														return 16959, d;
													end;
												end;
											else
												if p == 9097 then
													if ow(a) ~= b then
														l = C();
														return nil, d;
													end;
													return 66389, d;
												end;
											end;
										end;
										local F = 9097;
										while F do
											F, p = P(F, p);
										end;
										if l then
											return d(l, 1, l.n);
										end;
									end;
									local function aV(a, p, l)
										local d;
										local C;
										local P;
										local F;
										local f;
										local D;
										local R;
										local K;
										local x = yK.unpack or KM;
										local function S(...)
											return { n = G("#", ...), ... };
										end;
										local function o(d, C, P, F, f, D, R, x)
											if d > 71461.5 then
												if d > 85285 then
													if 89672.5 > d then
														if d > 87251 then
															if d == 87510 then
																if ow(a) == JH then
																	local d = aK[a];
																	if not d or d[V] == 0 then
																		K = S(aL(a, p, l));
																		return nil, C, P, F, f, D, R, x;
																	end;
																	local o = aJ(p) or 0;
																	local v;
																	if o == 0 then
																		v = d[d[V]];
																	else
																		v = d[(d[V] - o) + 1];
																	end;
																	local U = l;
																	if ow(U) ~= b then
																		K = S(aL(a, p, l));
																		return nil, C, P, F, f, D, R, x;
																	end;
																	au(U);
																	if not v then
																		if ow(U) ~= b then
																			K = S(nil);
																			return nil, C, P, F, f, D, R, x;
																		end;
																		local a = {};
																		K = S(Ji(a, 1, #U));
																		return nil, C, P, F, f, D, R, x;
																	end;
																	local s = v[3];
																	local c = {};
																	for a = 1, #U, 1 do
																		local p = U:sub(a, a);
																		if p == V then
																			c[a] = s and s[8732370] or k;
																		elseif p == y then
																			c[a] = ax;
																		elseif p == JT then
																			c[a] = v[4] or (s and s[2101668]) or -1;
																		elseif p == Jh then
																			c[a] = v[2];
																		elseif p == JO then
																			c[a] = s and #((s[14504425] or {})) or 0;
																			c[a + 1] = s and s[11953363] or false;
																		else
																			c[a] = nil;
																		end;
																	end;
																	local z = #U;
																	if U:find(JO) then
																		z = z + 1;
																	end;
																	K = S(Ji(c, 1, z));
																	return nil, C, P, F, f, D, R, x;
																end;
																return 44753, C, P, F, f, D, R, x;
															end;
														else
															if d == 86992 then
																x = #C;
																return 91835, C, P, F, f, D, R, x;
															end;
														end;
													else
														if 93897 > d then
															if d == 91835 then
																if C:find(JO) then
																	x = x + 1;
																end;
																return 52024, C, P, F, f, D, R, x;
															end;
														else
															if d == 95959 then
																R = {};
																return 73776, C, P, F, f, D, R, x;
															end;
														end;
													end;
												else
													if d > 78380 then
														if d < 83281 then
															if d == 82984 then
																au(C);
																return 69147, C, P, F, f, D, R, x;
															end;
														else
															if d == 83578 then
																if ow(a) == JX then
																	local p = av(P, 1);
																	local l = p and p[5] or 0;
																	if l > 0 then
																		if a <= l then
																			K = S(aL(a + 1, C));
																			return nil, C, P, F, f, D, R, x;
																		end;
																		a = a - l;
																	end;
																end;
																return 26559, C, P, F, f, D, R, x;
															end;
														end;
													else
														if d == 73776 then
															for a = 1, #C, 1 do
																local p = C:sub(a, a);
																if p == V then
																	R[a] = D and D[8732370] or k;
																elseif p == y then
																	R[a] = ax;
																elseif p == JT then
																	R[a] = (F and F[4]) or (D and D[2101668]) or -1;
																elseif p == Jh then
																	R[a] = f;
																elseif p == JO then
																	R[a] = D and #((D[14504425] or {})) or 0;
																	R[a + 1] = D and D[11953363] or false;
																else
																	R[a] = nil;
																end;
															end;
															return 86992, C, P, F, f, D, R, x;
														end;
													end;
												end;
											else
												if d < 54589 then
													if d < 35656 then
														if d == 26559 then
															if ow(a) == JX then
																if a == 0 then
																	if ow(C) ~= b then
																		K = S(aL(a, C));
																		return nil, C, P, F, f, D, R, x;
																	end;
																	local p = {};
																	for a = 1, #C, 1 do
																		local l = C:sub(a, a);
																		if l == V then
																			p[a] = z;
																		elseif l == y then
																			p[a] = JZ;
																		elseif l == JT then
																			p[a] = -1;
																		elseif l == Jh then
																			p[a] = aV;
																		elseif l == JO then
																			p[a] = 0;
																		else
																			p[a] = nil;
																		end;
																	end;
																	K = S(Ji(p, 1, #C));
																	return nil, C, P, F, f, D, R, x;
																end;
																F = av(P, a);
																if not F then
																	if P[V] > 0 and ow(C) == b then
																		local a = {};
																		local p = #C;
																		if C:find(JO) then
																			p = p + 1;
																		end;
																		K = S(Ji(a, 1, p));
																		return nil, C, P, F, f, D, R, x;
																	end;
																	K = S(aL(a + 1, C));
																	return nil, C, P, F, f, D, R, x;
																end;
																f = F[2];
															else
																if not aH[a] then
																	K = S(aL(a, C));
																	return nil, C, P, F, f, D, R, x;
																end;
																f = a;
																F = { [2] = a, [3] = aH[a] };
															end;
															return 58944, C, P, F, f, D, R, x;
														end;
													else
														if d < 48388.5 then
															if d == 44753 then
																C = p;
																return 57154, C, P, F, f, D, R, x;
															end;
														else
															if d == 52024 then
																K = S(Ji(R, 1, x));
																return nil, C, P, F, f, D, R, x;
															end;
														end;
													end;
												else
													if d > 58444 then
														if d > 64045.5 then
															if d == 69147 then
																P = ao();
																return 83578, C, P, F, f, D, R, x;
															end;
														else
															if d == 58944 then
																if ow(C) ~= b then
																	K = S(aL(a, C));
																	return nil, C, P, F, f, D, R, x;
																end;
																return 57944, C, P, F, f, D, R, x;
															end;
														end;
													else
														if 57549 > d then
															if d == 57154 then
																if ow(a) == JX and a < 0 then
																	aa(JK, 2);
																end;
																return 82984, C, P, F, f, D, R, x;
															end;
														else
															if d == 57944 then
																D = F and F[3];
																return 95959, C, P, F, f, D, R, x;
															end;
														end;
													end;
												end;
											end;
										end;
										local v = 87510;
										while v do
											v, d, C, P, F, f, D, R = o(v, d, C, P, F, f, D, R);
										end;
										if K then
											return x(K, 1, K.n);
										end;
									end;
									local function an(...)
										local a;
										local p;
										local l, d, C;
										local P;
										local F;
										local f;
										local D = yK.unpack or KM;
										local function R(...)
											return { n = G("#", ...), ... };
										end;
										local function K(a, p, l, d, C, P, F, D, ...)
											if a > 34973.5 then
												if 58955 > a then
													if a > 43360.5 then
														if a == 49591 then
															f = R(yK[JS](F, JI) .. JI);
															return nil, p, l, d, C, P, F, D, ...;
														end;
													else
														if a == 37130 then
															F = {};
															return 72420, p, l, d, C, P, F, D, ...;
														end;
													end;
												else
													if 70369.5 > a then
														if a == 68319 then
															p = aR(...);
															return 32817, p, l, d, C, P, F, D, ...;
														end;
													else
														if 85889.5 > a then
															if a == 72420 then
																if P ~= nil then
																	F[#F + 1] = aC(P);
																end;
																return 2594, p, l, d, C, P, F, D, ...;
															end;
														else
															if a == 99359 then
																for a = D, 1, -1 do
																	local p = d[a];
																	if p then
																		local a = p[3];
																		local l = a and a[8732370] or k;
																		local d = p[4] or (a and a[2101668]) or 0;
																		local C = ((ax or JP)) .. (e .. d);
																		if l ~= k then
																			C = C .. (Jx .. l);
																		end;
																		F[#F + 1] = C;
																	end;
																end;
																return 49591, p, l, d, C, P, F, D, ...;
															end;
														end;
													end;
												end;
											else
												if a > 9915.5 then
													if a > 23081 then
														if a == 32817 then
															l = p[1];
															return 13345, p, l, d, C, P, F, D, ...;
														end;
													else
														if a == 13345 then
															if ow(l) == JH then
																d = aK[l] or { [V] = 0 };
																P = p[2];
																C = aJ(p[3]) or 0;
															else
																d = ao();
																P = l;
																C = aJ(p[2]) or 1;
															end;
															return 37130, p, l, d, C, P, F, D, ...;
														end;
													end;
												else
													if a > 4540 then
														if a == 6486 then
															if P ~= nil or ow(p[1]) ~= JH then
																D = D + 1;
															end;
															return 99359, p, l, d, C, P, F, D, ...;
														end;
													else
														if a == 2594 then
															D = d[V] - C;
															return 6486, p, l, d, C, P, F, D, ...;
														end;
													end;
												end;
											end;
										end;
										local x = 68319;
										while x do
											x, a, p, l, d, C, P, F = K(x, a, p, l, d, C, P, F, ...);
										end;
										if f then
											return D(f, 1, f.n);
										end;
									end;
									local ay;
									local aG;
									local function am(a, p, l, d, C, P, F)
										local f, D;
										local R, K;
										local x, S, o, v;
										local s;
										local c, z, B, j, g, E, y, m;
										local t;
										local k = 1;
										while true do
											if k <= 3 then
												if k <= 1 then
													if k == 1 then
														f, D = a[14467841], a[2740438];
														k = 2;
													end;
												else
													if k <= 2 then
														if k == 2 then
															R, K = f[5252006], f[14136061];
															k = 3;
														end;
													else
														if k == 3 then
															x, S, o, v = f[7523420], f[8466996], f[3898373], f[10670481];
															k = 4;
														end;
													end;
												end;
											else
												if k <= 4 then
													if k == 4 then
														s = 1;
														k = 5;
													end;
												else
													if k <= 5 then
														if k == 5 then
															t = l[4];
															k = 6;
														end;
													else
														if k == 6 then
															while true do
																local f = s;
																s = s + 1;
																c = R[f];
																local k = K[f];
																if k and k ~= t then
																	t = k;
																	l[4] = k;
																	aS[r] = k;
																end;
																z = x[f];
																if c < 0 then
																	c = -c;
																	y = c % 65;
																	E = ((c - y)) / 65;
																	c = y;
																	if E ~= t then
																		t = E;
																		l[4] = E;
																		aS[r] = E;
																	end;
																end;
																if c <= 31 then
																	if c <= 30 then
																		if c <= 23 then
																			if c <= 3 then
																				if c <= 2 then
																					if c <= 1 then
																						if c == 1 then
																							B = S[f];
																							l[1] = nil;
																							l[2] = nil;
																							l[3] = nil;
																							P[V] = F;
																							return d[z], d[B];
																						else
																							aI(c);
																						end;
																					else
																						if c == 2 then
																							B = S[f];
																							j = o[f];
																							d[z] = d[B] ^ d[j];
																						else
																							aI(c);
																						end;
																					end;
																				else
																					if c == 3 then
																						B = S[f];
																						j = o[f];
																						d[z] = d[B] + d[j];
																					else
																						aI(c);
																					end;
																				end;
																			else
																				if c <= 6 then
																					if c <= 5 then
																						if c <= 4 then
																							if c == 4 then
																								B = S[f];
																								d[z] = not d[B];
																							else
																								aI(c);
																							end;
																						else
																							if c == 5 then
																								B = S[f];
																								j = o[f];
																								d[z] = d[B] > d[j];
																							else
																								aI(c);
																							end;
																						end;
																					else
																						if c == 6 then
																							B = S[f];
																							d[z] = D[B];
																						else
																							aI(c);
																						end;
																					end;
																				else
																					if c <= 13 then
																						if c <= 9 then
																							if c <= 8 then
																								if c <= 7 then
																									if c == 7 then
																										d[z] = ay[U];
																									else
																										aI(c);
																									end;
																								else
																									if c == 8 then
																										B = S[f];
																										j = o[f];
																										d[z] = d[B] .. d[j];
																									else
																										aI(c);
																									end;
																								end;
																							else
																								if c == 9 then
																									B = S[f];
																									j = o[f];
																									E = aJ(d[z]);
																									if E == nil then
																										aa(JE .. (ow(d[z]) .. Ju), 0);
																									end;
																									d[z] = E;
																									E = aJ(d[B]);
																									if E == nil then
																										aa(JV .. (ow(d[B]) .. Ju), 0);
																									end;
																									d[B] = E;
																									E = aJ(d[j]);
																									if E == nil then
																										aa(Jn .. (ow(d[j]) .. Ju), 0);
																									end;
																									d[j] = E;
																								else
																									aI(c);
																								end;
																							end;
																						else
																							if c <= 12 then
																								if c <= 11 then
																									if c <= 10 then
																										if c == 10 then
																											B = S[f];
																											j = o[f];
																											d[z] = d[B] - d[j];
																										else
																											aI(c);
																										end;
																									else
																										if c == 11 then
																											d[z] = nil;
																										else
																											aI(c);
																										end;
																									end;
																								else
																									if c == 12 then
																										B = S[f];
																										d[z] = d[B];
																									else
																										aI(c);
																									end;
																								end;
																							else
																								if c == 13 then
																									B = S[f];
																									j = o[f];
																									g = v[f];
																									E = d[B];
																									if z ~= 0 then
																										d[z] = nil;
																									end;
																									if Je and (E == Je and ((d[j[1]] == nil or d[j[1]] == 1))) then
																										if not l[1] then
																											l[1] = Je(l[2]);
																										end;
																										if g == -1 then
																											d[z] = { [-3844885] = 1, l[1] };
																										elseif g == 2 then
																											d[z], d[z + 1] = l[1], nil;
																										elseif g == 1 then
																											d[z] = l[1];
																										end;
																									else
																										local a = aH[E];
																										local p = a == nil and not aT[E];
																										if p then
																											l[5] = ((l[5] or 0)) + 1;
																										end;
																										if g == -1 then
																											d[z] = aR(E(d[j[1]], d[j[2]]));
																										elseif g == 2 then
																											d[z], d[z + 1] = E(d[j[1]], d[j[2]]);
																										elseif g == 1 then
																											d[z] = E(d[j[1]], d[j[2]]);
																										else
																											E(d[j[1]], d[j[2]]);
																										end;
																										if p then
																											l[5] = l[5] - 1;
																										end;
																									end;
																								else
																									aI(c);
																								end;
																							end;
																						end;
																					else
																						if c <= 14 then
																							if c == 14 then
																								B = S[f];
																								j = o[f];
																								g = v[f];
																								if d[g] ~= d[g] then
																									d[z] = false;
																								elseif d[g] > 0 then
																									d[z] = d[B] <= d[j];
																								else
																									d[z] = d[B] >= d[j];
																								end;
																							else
																								aI(c);
																							end;
																						else
																							if c <= 21 then
																								if c <= 17 then
																									if c <= 15 then
																										if c == 15 then
																											l[1] = nil;
																											l[2] = nil;
																											l[3] = nil;
																											P[V] = F;
																											return;
																										else
																											aI(c);
																										end;
																									else
																										if c <= 16 then
																											if c == 16 then
																												B = S[f];
																												if Je and not l[1] then
																													l[1] = Je(l[2]);
																												end;
																												E = l[1][D[B]];
																												if E == Je then
																													E = ay[Jo];
																												elseif E == JA then
																													E = ay[Jv];
																												elseif E == aq then
																													E = ay[Jw];
																												elseif E == aF then
																													E = ay[Js];
																												elseif E == al then
																													E = ay[JY];
																												elseif E == aX then
																													E = ay[JB];
																												elseif E == aa then
																													E = ay[Jj];
																												elseif E == ad then
																													E = ay[Jg];
																												end;
																												d[z] = E;
																											else
																												aI(c);
																											end;
																										else
																											if c == 17 then
																												B = S[f];
																												j = o[f];
																												d[z] = d[B][j];
																											else
																												aI(c);
																											end;
																										end;
																									end;
																								else
																									if c <= 19 then
																										if c <= 18 then
																											if c == 18 then
																												B = S[f];
																												j = o[f];
																												d[z] = d[B] == d[j];
																											else
																												aI(c);
																											end;
																										else
																											if c == 19 then
																												B = S[f];
																												j = o[f];
																												if ow(j) == Jy then
																													for a = 1, #j, 1 do
																														d[z][(B + a) - 1] = d[j[a]];
																													end;
																												else
																													E = d[j];
																													for a = 1, E[-3844885], 1 do
																														d[z][(B + a) - 1] = E[a];
																													end;
																												end;
																											else
																												aI(c);
																											end;
																										end;
																									else
																										if c <= 20 then
																											if c == 20 then
																												B = S[f];
																												p[z][1] = d[B];
																											else
																												aI(c);
																											end;
																										else
																											if c == 21 then
																												B = S[f];
																												g = v[f];
																												E = d[B];
																												if z ~= 0 then
																													d[z] = nil;
																												end;
																												if Je and E == Je then
																													if not l[1] then
																														l[1] = Je(l[2]);
																													end;
																													if g == -1 then
																														d[z] = { [-3844885] = 1, l[1] };
																													elseif g == 2 then
																														d[z], d[z + 1] = l[1], nil;
																													elseif g == 1 then
																														d[z] = l[1];
																													end;
																												else
																													local a = aH[E];
																													local p = a == nil and not aT[E];
																													if p then
																														l[5] = ((l[5] or 0)) + 1;
																													end;
																													if g == -1 then
																														d[z] = aR(E());
																													elseif g == 2 then
																														d[z], d[z + 1] = E();
																													elseif g == 1 then
																														d[z] = E();
																													else
																														E();
																													end;
																													if p then
																														l[5] = l[5] - 1;
																													end;
																												end;
																											else
																												aI(c);
																											end;
																										end;
																									end;
																								end;
																							else
																								if c <= 22 then
																									if c == 22 then
																										B = S[f];
																										j = o[f];
																										g = v[f];
																										E = d[B];
																										if z ~= 0 then
																											d[z] = nil;
																										end;
																										if Je and (E == Je and ((d[j[1]] == nil or d[j[1]] == 1))) then
																											if not l[1] then
																												l[1] = Je(l[2]);
																											end;
																											if g == -1 then
																												d[z] = { [-3844885] = 1, l[1] };
																											elseif g == 2 then
																												d[z], d[z + 1] = l[1], nil;
																											elseif g == 1 then
																												d[z] = l[1];
																											end;
																										else
																											local a = aH[E];
																											local p = a == nil and not aT[E];
																											if p then
																												l[5] = ((l[5] or 0)) + 1;
																											end;
																											if g == -1 then
																												d[z] = aR(E(d[j[1]]));
																											elseif g == 2 then
																												d[z], d[z + 1] = E(d[j[1]]);
																											elseif g == 1 then
																												d[z] = E(d[j[1]]);
																											else
																												E(d[j[1]]);
																											end;
																											if p then
																												l[5] = l[5] - 1;
																											end;
																										end;
																									else
																										aI(c);
																									end;
																								else
																									if c == 23 then
																										B = S[f];
																										if Je and not l[1] then
																											l[1] = Je(l[2]);
																										end;
																										l[1][D[z]] = d[B];
																									else
																										aI(c);
																									end;
																								end;
																							end;
																						end;
																					end;
																				end;
																			end;
																		else
																			if c <= 24 then
																				if c == 24 then
																					B = S[f];
																					j = o[f];
																					d[z] = d[B] * d[j];
																				else
																					aI(c);
																				end;
																			else
																				if c <= 25 then
																					if c == 25 then
																						d[z] = nil;
																						d[z] = {};
																					else
																						aI(c);
																					end;
																				else
																					if c <= 26 then
																						if c == 26 then
																							B = S[f];
																							j = o[f];
																							d[z][d[B]] = d[j];
																						else
																							aI(c);
																						end;
																					else
																						if c <= 28 then
																							if c <= 27 then
																								if c == 27 then
																									B = S[f];
																									d[z] = -d[B];
																								else
																									aI(c);
																								end;
																							else
																								if c == 28 then
																									B = S[f];
																									j = o[f];
																									d[z] = d[B] <= d[j];
																								else
																									aI(c);
																								end;
																							end;
																						else
																							if c <= 29 then
																								if c == 29 then
																									B = S[f];
																									E = ((a[4875535] or {}))[B];
																									local C = E[14437437];
																									y = {};
																									if C then
																										for a = 1, #C, 1 do
																											local l = C[a];
																											if l < 0 then
																												y[a] = p[-l];
																											else
																												y[a] = d[l];
																											end;
																										end;
																									end;
																									if Je and not l[1] then
																										l[1] = Je(l[2]);
																									end;
																									d[z] = aG(E, y, l[1]);
																								else
																									aI(c);
																								end;
																							else
																								if c == 30 then
																									E = d[z];
																									if Je and E == Je then
																										if not l[1] then
																											l[1] = Je(l[2]);
																										end;
																										local a = l[1];
																										l[1] = nil;
																										l[2] = nil;
																										l[3] = nil;
																										P[V] = F;
																										return a;
																									end;
																									if E == l[2] then
																										local p, l = ah(a);
																										d, C = p, l;
																										s = 1;
																									else
																										if aH[E] == nil and not aT[E] then
																											l[5] = ((l[5] or 0)) + 1;
																										end;
																										local a = aR(E());
																										l[1] = nil;
																										l[2] = nil;
																										l[3] = nil;
																										P[V] = F;
																										return Ji(a, 1, a[-3844885]);
																									end;
																								else
																									aI(c);
																								end;
																							end;
																						end;
																					end;
																				end;
																			end;
																		end;
																	else
																		if c == 31 then
																			d[z] = nil;
																		else
																			aI(c);
																		end;
																	end;
																else
																	if c <= 55 then
																		if c <= 39 then
																			if c <= 38 then
																				if c <= 34 then
																					if c <= 32 then
																						if c == 32 then
																							B = S[f];
																							E = d[B];
																							d[z] = nil;
																							d[z] = { E };
																						else
																							aI(c);
																						end;
																					else
																						if c <= 33 then
																							if c == 33 then
																								B = S[f];
																								d[z] = d[B][1];
																							else
																								aI(c);
																							end;
																						else
																							if c == 34 then
																								B = S[f];
																								j = o[f];
																								g = v[f];
																								d[z] = d[B] + d[j];
																								d[z] = d[z] - d[g];
																							else
																								aI(c);
																							end;
																						end;
																					end;
																				else
																					if c <= 36 then
																						if c <= 35 then
																							if c == 35 then
																								s = z;
																							else
																								aI(c);
																							end;
																						else
																							if c == 36 then
																								E = d[z];
																								y = ow(E);
																								if y == JX or y == b or y == JG then
																									aa(Jm .. (y .. Jr), 2);
																								end;
																							else
																								aI(c);
																							end;
																						end;
																					else
																						if c <= 37 then
																							if c == 37 then
																								B = S[f];
																								E = d[z];
																								d[z] = nil;
																								if E then
																									s = B;
																								end;
																							else
																								aI(c);
																							end;
																						else
																							if c == 38 then
																								B = S[f];
																								j = o[f];
																								d[z] = nil;
																							else
																								aI(c);
																							end;
																						end;
																					end;
																				end;
																			else
																				if c == 39 then
																					B = S[f];
																					j = o[f];
																					g = v[f];
																					if j == 0 then
																						E = d[z] + 1;
																						d[z] = E;
																						if E <= d[B] then
																							s = g;
																						end;
																					else
																						E = d[z] + d[j];
																						d[z] = E;
																						if E ~= E then
 
																						elseif d[j] ~= d[j] then
 
																						elseif d[j] > 0 then
																							if E <= d[B] then
																								s = g;
																							end;
																						else
																							if E >= d[B] then
																								s = g;
																							end;
																						end;
																					end;
																				else
																					aI(c);
																				end;
																			end;
																		else
																			if c <= 53 then
																				if c <= 41 then
																					if c <= 40 then
																						if c == 40 then
																							B = S[f];
																							j = o[f];
																							E = { [-3844885] = 0 };
																							for a, p in ap(B) do
																								E[-3844885] = E[-3844885] + 1;
																								E[E[-3844885]] = d[p];
																							end;
																							if j ~= 0 then
																								y = d[j];
																								for a = 1, y[-3844885], 1 do
																									E[-3844885] = E[-3844885] + 1;
																									E[E[-3844885]] = y[a];
																								end;
																							end;
																							d[z] = E;
																						else
																							aI(c);
																						end;
																					else
																						if c == 41 then
																							B = S[f];
																							E = d[z];
																							d[z] = nil;
																							if not E then
																								s = B;
																							end;
																						else
																							aI(c);
																						end;
																					end;
																				else
																					if c <= 42 then
																						if c == 42 then
																							B = S[f];
																							if Je and not l[1] then
																								l[1] = Je(l[2]);
																							end;
																							d[z] = nil;
																							d[z] = l[1][D[B]];
																						else
																							aI(c);
																						end;
																					else
																						if c <= 51 then
																							if c <= 44 then
																								if c <= 43 then
																									if c == 43 then
																										B = S[f];
																										E, y = d[z], d[B];
																										if Je and (E == Je and ((y[-3844885] == 0 or y[1] == nil or y[1] == 1))) then
																											if not l[1] then
																												l[1] = Je(l[2]);
																											end;
																											local a = l[1];
																											l[1] = nil;
																											l[2] = nil;
																											l[3] = nil;
																											P[V] = F;
																											return a;
																										end;
																										if E == l[2] then
																											local p, l = ah(a, Ji(y, 1, y[-3844885]));
																											d, C = p, l;
																											s = 1;
																										else
																											if aH[E] == nil and not aT[E] then
																												l[5] = ((l[5] or 0)) + 1;
																											end;
																											local a = aR(E(Ji(y, 1, y[-3844885])));
																											l[1] = nil;
																											l[2] = nil;
																											l[3] = nil;
																											P[V] = F;
																											return Ji(a, 1, a[-3844885]);
																										end;
																									else
																										aI(c);
																									end;
																								else
																									if c == 44 then
																										B = S[f];
																										d[z] = #d[B];
																									else
																										aI(c);
																									end;
																								end;
																							else
																								if c <= 47 then
																									if c <= 45 then
																										if c == 45 then
																											l[1] = nil;
																											l[2] = nil;
																											l[3] = nil;
																											P[V] = F;
																											return d[z];
																										else
																											aI(c);
																										end;
																									else
																										if c <= 46 then
																											if c == 46 then
																												B = S[f];
																												j = o[f];
																												d[z] = d[B] ~= d[j];
																											else
																												aI(c);
																											end;
																										else
																											if c == 47 then
																												B = S[f];
																												j = o[f];
																												l[1] = nil;
																												l[2] = nil;
																												l[3] = nil;
																												P[V] = F;
																												return d[z], d[B], d[j];
																											else
																												aI(c);
																											end;
																										end;
																									end;
																								else
																									if c <= 49 then
																										if c <= 48 then
																											if c == 48 then
																												B = S[f];
																												j = o[f];
																												d[z] = d[B] < d[j];
																											else
																												aI(c);
																											end;
																										else
																											if c == 49 then
																												B = S[f];
																												j = o[f];
																												d[z] = d[B] / d[j];
																											else
																												aI(c);
																											end;
																										end;
																									else
																										if c <= 50 then
																											if c == 50 then
																												B = S[f];
																												j = o[f];
																												g = v[f];
																												E = d[z];
																												y = d[B];
																												m = d[j];
																												local a, p;
																												if JM and E == JM then
																													a, p = JM(y, m);
																												elseif Je and (E == Je and ((y == nil or y == 1))) then
																													if not l[1] then
																														l[1] = Je(l[2]);
																													end;
																													a, p = l[1], nil;
																												else
																													local d = aH[E];
																													local C = d == nil and not aT[E];
																													local F;
																													if d ~= nil then
																														F = P[n] or 0;
																														P[n] = F + 2;
																														if P[n] > 1000000 then
																															aa(Jb, 2);
																														end;
																													end;
																													if C then
																														l[5] = ((l[5] or 0)) + 1;
																													end;
																													a, p = E(y, m);
																													if C then
																														l[5] = l[5] - 1;
																													end;
																													if F then
																														P[n] = F;
																													end;
																												end;
																												if a == nil then
																													s = g[1];
																												else
																													d[j] = a;
																													E = g[2];
																													if E < 0 then
																														d[-E] = { a };
																													else
																														d[E] = a;
																													end;
																													E = g[3];
																													if E < 0 then
																														d[-E] = { p };
																													else
																														d[E] = p;
																													end;
																													if g[4] ~= 0 then
																														s = g[4];
																													end;
																												end;
																											else
																												aI(c);
																											end;
																										else
																											if c == 51 then
																												B = S[f];
																												j = o[f];
																												g = v[f];
																												E = d[B];
																												if z ~= 0 then
																													d[z] = nil;
																												end;
																												if Je and (E == Je and ((d[j[1]] == nil or d[j[1]] == 1))) then
																													if not l[1] then
																														l[1] = Je(l[2]);
																													end;
																													if g == -1 then
																														d[z] = { [-3844885] = 1, l[1] };
																													elseif g == 2 then
																														d[z], d[z + 1] = l[1], nil;
																													elseif g == 1 then
																														d[z] = l[1];
																													end;
																												else
																													local a = aH[E];
																													local p = a == nil and not aT[E];
																													if p then
																														l[5] = ((l[5] or 0)) + 1;
																													end;
																													if g == -1 then
																														d[z] = aR(E(d[j[1]], d[j[2]], d[j[3]]));
																													elseif g == 2 then
																														d[z], d[z + 1] = E(d[j[1]], d[j[2]], d[j[3]]);
																													elseif g == 1 then
																														d[z] = E(d[j[1]], d[j[2]], d[j[3]]);
																													else
																														E(d[j[1]], d[j[2]], d[j[3]]);
																													end;
																													if p then
																														l[5] = l[5] - 1;
																													end;
																												end;
																											else
																												aI(c);
																											end;
																										end;
																									end;
																								end;
																							end;
																						else
																							if c <= 52 then
																								if c == 52 then
																									B = S[f];
																									j = o[f];
																									d[z] = d[B] % d[j];
																								else
																									aI(c);
																								end;
																							else
																								if c == 53 then
																									B = S[f];
																									d[z] = p[B][1];
																								else
																									aI(c);
																								end;
																							end;
																						end;
																					end;
																				end;
																			else
																				if c <= 54 then
																					if c == 54 then
																						for a = 1, #z, 1 do
																							d[z[a]] = nil;
																						end;
																					else
																						aI(c);
																					end;
																				else
																					if c == 55 then
																						B = S[f];
																						E = d[z];
																						if Je and (E == Je and ((d[B[1]] == nil or d[B[1]] == 1))) then
																							if not l[1] then
																								l[1] = Je(l[2]);
																							end;
																							local a = l[1];
																							l[1] = nil;
																							l[2] = nil;
																							l[3] = nil;
																							P[V] = F;
																							return a;
																						end;
																						if E == l[2] then
																							local p, l = ah(a, d[B[1]], d[B[2]]);
																							d, C = p, l;
																							s = 1;
																						else
																							if aH[E] == nil and not aT[E] then
																								l[5] = ((l[5] or 0)) + 1;
																							end;
																							local a = aR(E(d[B[1]], d[B[2]]));
																							l[1] = nil;
																							l[2] = nil;
																							l[3] = nil;
																							P[V] = F;
																							return Ji(a, 1, a[-3844885]);
																						end;
																					else
																						aI(c);
																					end;
																				end;
																			end;
																		end;
																	else
																		if c <= 56 then
																			if c == 56 then
																				B = S[f];
																				j = o[f];
																				if z ~= B and z ~= j then
																					d[z] = nil;
																				end;
																				d[z] = d[B][d[j]];
																			else
																				aI(c);
																			end;
																		else
																			if c <= 60 then
																				if c <= 58 then
																					if c <= 57 then
																						if c == 57 then
																							E = d[z];
																							l[1] = nil;
																							l[2] = nil;
																							l[3] = nil;
																							P[V] = F;
																							return Ji(E, 1, E[-3844885]);
																						else
																							aI(c);
																						end;
																					else
																						if c == 58 then
																							B = S[f];
																							E = d[z];
																							if Je and (E == Je and ((d[B[1]] == nil or d[B[1]] == 1))) then
																								if not l[1] then
																									l[1] = Je(l[2]);
																								end;
																								local a = l[1];
																								l[1] = nil;
																								l[2] = nil;
																								l[3] = nil;
																								P[V] = F;
																								return a;
																							end;
																							if E == l[2] then
																								local p, l = ah(a, d[B[1]]);
																								d, C = p, l;
																								s = 1;
																							else
																								if aH[E] == nil and not aT[E] then
																									l[5] = ((l[5] or 0)) + 1;
																								end;
																								local a = aR(E(d[B[1]]));
																								l[1] = nil;
																								l[2] = nil;
																								l[3] = nil;
																								P[V] = F;
																								return Ji(a, 1, a[-3844885]);
																							end;
																						else
																							aI(c);
																						end;
																					end;
																				else
																					if c <= 59 then
																						if c == 59 then
																							B = S[f];
																							j = o[f];
																							E = d[z];
																							if E == nil then
																								y = d[B];
																								m = d[j];
																								if ow(y) == Jy or ow(y) == b or ow(y) == JN then
																									aa(Jt .. (m .. (Jk .. ow(y))), 2);
																								end;
																							end;
																						else
																							aI(c);
																						end;
																					else
																						if c == 60 then
																							B = S[f];
																							j = o[f];
																							g = v[f];
																							E, y = d[B], d[j];
																							if z ~= 0 then
																								d[z] = nil;
																							end;
																							if Je and (E == Je and ((y[-3844885] == 0 or y[1] == nil or y[1] == 1))) then
																								if not l[1] then
																									l[1] = Je(l[2]);
																								end;
																								if g == -1 then
																									d[z] = { [-3844885] = 1, l[1] };
																								elseif g == 1 then
																									d[z] = l[1];
																								end;
																							else
																								local a = aH[E] == nil and not aT[E];
																								local p, C;
																								if aH[E] ~= nil then
																									p = P[n] or 0;
																									C = y[-3844885];
																									P[n] = p + C;
																									if P[n] > 1000000 then
																										aa(Jb, 2);
																									end;
																								end;
																								if a then
																									l[5] = ((l[5] or 0)) + 1;
																								end;
																								if g == -1 then
																									d[z] = aR(E(Ji(y, 1, y[-3844885])));
																								elseif g == 1 then
																									d[z] = E(Ji(y, 1, y[-3844885]));
																								else
																									E(Ji(y, 1, y[-3844885]));
																								end;
																								if a then
																									l[5] = l[5] - 1;
																								end;
																								if p then
																									P[n] = p;
																								end;
																							end;
																						else
																							aI(c);
																						end;
																					end;
																				end;
																			else
																				if c <= 62 then
																					if c <= 61 then
																						if c == 61 then
																							B = S[f];
																							E = d[z];
																							if Je and (E == Je and ((d[B[1]] == nil or d[B[1]] == 1))) then
																								if not l[1] then
																									l[1] = Je(l[2]);
																								end;
																								local a = l[1];
																								l[1] = nil;
																								l[2] = nil;
																								l[3] = nil;
																								P[V] = F;
																								return a;
																							end;
																							if E == l[2] then
																								local p, l = ah(a, d[B[1]], d[B[2]], d[B[3]]);
																								d, C = p, l;
																								s = 1;
																							else
																								if aH[E] == nil and not aT[E] then
																									l[5] = ((l[5] or 0)) + 1;
																								end;
																								local a = aR(E(d[B[1]], d[B[2]], d[B[3]]));
																								l[1] = nil;
																								l[2] = nil;
																								l[3] = nil;
																								P[V] = F;
																								return Ji(a, 1, a[-3844885]);
																							end;
																						else
																							aI(c);
																						end;
																					else
																						if c == 62 then
																							B = S[f];
																							j = o[f];
																							d[z] = d[B] >= d[j];
																						else
																							aI(c);
																						end;
																					end;
																				else
																					if c <= 63 then
																						if c == 63 then
																							B = S[f];
																							d[z][1] = d[B];
																						else
																							aI(c);
																						end;
																					else
																						if c == 64 then
																							d[z] = C;
																						else
																							aI(c);
																						end;
																					end;
																				end;
																			end;
																		end;
																	end;
																end;
															end;
															k = 0;
														end;
													end;
												end;
											end;
											if k == 0 then
												break;
											end;
										end;
									end;
									local ar;
									local ab;
									local aN = 1;
									while true do
										if aN <= 22 then
											if aN <= 11 then
												if aN <= 5 then
													if aN <= 2 then
														if aN <= 1 then
															if aN == 1 then
																o = C;
																aN = 2;
															end;
														else
															if aN == 2 then
																v, U, s, c, z, B, j, g, E, V, n, y, m, r, b, t, k, e, A, i, JJ, Ja, JQ, Jp, Jl, JX, Jd, JC, JP, JF, Jq, Jf, JD, JL, JW, JR, JH, JT, Jh, JO, JK, JZ, Jx, JS, JI, Jo, Jv, Jw, JU, Js, Jc, Jz, JY, JB, Jj, Jg, JE, Ju, JV, Jn, Jy, JG, Jm, Jr, Jb, JN, Jt, Jk = o[1], o[2], o[3], o[4], o[5], o[6], o[7], o[8], o[9], o[10], o[11], o[12], o[13], o[14], o[15], o[16], o[17], o[18], o[19], o[20], o[21], o[22], o[23], o[24], o[25], o[26], o[27], o[28], o[29], o[30], o[31], o[32], o[33], o[34], o[35], o[36], o[37], o[38], o[39], o[40], o[41], o[42], o[43], o[44], o[45], o[46], o[47], o[48], o[49], o[50], o[51], o[52], o[53], o[54], o[55], o[56], o[57], o[58], o[59], o[60], o[61], o[62], o[63], o[64], o[65], o[66], o[67], o[68];
																aN = 3;
															end;
														end;
													else
														if aN <= 3 then
															if aN == 3 then
																Je, JA = p, d;
																aN = 4;
															end;
														else
															if aN <= 4 then
																if aN == 4 then
																	Ji = P or yK[v];
																	aN = 5;
																end;
															else
																if aN == 5 then
																	JM = u;
																	aN = 6;
																end;
															end;
														end;
													end;
												else
													if aN <= 8 then
														if aN <= 6 then
															if aN == 6 then
																aJ, aa = S, F;
																aN = 7;
															end;
														else
															if aN <= 7 then
																if aN == 7 then
																	aQ, ap = R, I;
																	aN = 8;
																end;
															else
																if aN == 8 then
																	al, aX = W, MH;
																	aN = 9;
																end;
															end;
														end;
													else
														if aN <= 9 then
															if aN == 9 then
																ad = h;
																aN = 10;
															end;
														else
															if aN <= 10 then
																if aN == 10 then
																	aC = aE;
																	aN = 11;
																end;
															else
																if aN == 11 then
																	aP = yK and yK[U];
																	aN = 12;
																end;
															end;
														end;
													end;
												end;
											else
												if aN <= 16 then
													if aN <= 13 then
														if aN <= 12 then
															if aN == 12 then
																aF = Y;
																aN = 13;
															end;
														else
															if aN == 13 then
																aq = O or L;
																aN = 14;
															end;
														end;
													else
														if aN <= 14 then
															if aN == 14 then
																af = M and M[s];
																aN = 15;
															end;
														else
															if aN <= 15 then
																if aN == 15 then
																	aD = yK[c];
																	aN = 16;
																end;
															else
																if aN == 16 then
																	aL = aF and aF[z];
																	aN = 17;
																end;
															end;
														end;
													end;
												else
													if aN <= 19 then
														if aN <= 17 then
															if aN == 17 then
																aW = aF and aF[B];
																aN = 18;
															end;
														else
															if aN <= 18 then
																if aN == 18 then
																	aH = D({}, { [g] = E });
																	aN = 19;
																end;
															else
																if aN == 19 then
																	aT = {};
																	aN = 20;
																end;
															end;
														end;
													else
														if aN <= 20 then
															if aN == 20 then
																aO = { [V] = 0, [n] = 0 };
																aN = 21;
															end;
														else
															if aN <= 21 then
																if aN == 21 then
																	aK = D({}, { [g] = E });
																	aN = 22;
																end;
															else
																if aN == 22 then
																	aZ = Je and Je(1) or l or T;
																	aN = 23;
																end;
															end;
														end;
													end;
												end;
											end;
										else
											if aN <= 33 then
												if aN <= 27 then
													if aN <= 24 then
														if aN <= 23 then
															if aN == 23 then
																ax = (aL and aL(1, y)) or m;
																aN = 24;
															end;
														else
															if aN == 24 then
																__Prometheus0x5b_line_state = { [r] = 1 };
																aN = 25;
															end;
														end;
													else
														if aN <= 25 then
															if aN == 25 then
																aS = __Prometheus0x5b_line_state;
																aN = 26;
															end;
														else
															if aN <= 26 then
																if aN == 26 then
																	__Prometheus0x5b_map_error = function(a)
																			local p;
																			local l;
																			local d = yK.unpack or KM;
																			local function C(...)
																				return { n = G("#", ...), ... };
																			end;
																			local function P(p, d)
																				if p > 49861 then
																					if p < 72042.5 then
																						if p == 55053 then
																							l = C(ax .. (e .. (aS[r] .. (A .. (aE(aS[i]) .. (JJ .. d))))));
																							return nil, d;
																						end;
																					else
																						if p == 89032 then
																							if d == a then
																								l = C(a);
																								return nil, d;
																							end;
																							return 55053, d;
																						end;
																					end;
																				else
																					if p < 31963 then
																						if p == 19257 then
																							d = a:gsub(t, k, 1);
																							return 89032, d;
																						end;
																					else
																						if p == 44669 then
																							if ow(a) ~= b then
																								l = C(a);
																								return nil, d;
																							end;
																							return 19257, d;
																						end;
																					end;
																				end;
																			end;
																			local F = 44669;
																			while F do
																				F, p = P(F, p);
																			end;
																			if l then
																				return d(l, 1, l.n);
																			end;
																		end;
																	aN = 27;
																end;
															else
																if aN == 27 then
																	ay = {
																			[Jo] = as,
																			[Jv] = ac,
																			[Jw] = az,
																			[JU] = az,
																			[Js] = D({ [z] = aV, [B] = an, [Jc] = aV }, { [Jz] = aF }),
																			[JY] = aj,
																			[JB] = ag,
																			[Jj] = aY,
																			[Jg] = aB,
																			[U] = aU,
																		};
																	aN = 28;
																end;
															end;
														end;
													end;
												else
													if aN <= 30 then
														if aN <= 28 then
															if aN == 28 then
																aT[ay[Jo]] = true;
																aN = 29;
															end;
														else
															if aN <= 29 then
																if aN == 29 then
																	aT[ay[Jv]] = true;
																	aN = 30;
																end;
															else
																if aN == 30 then
																	aT[ay[Jw]] = true;
																	aN = 31;
																end;
															end;
														end;
													else
														if aN <= 31 then
															if aN == 31 then
																aT[ay[JU]] = true;
																aN = 32;
															end;
														else
															if aN <= 32 then
																if aN == 32 then
																	aT[ay[JY]] = true;
																	aN = 33;
																end;
															else
																if aN == 33 then
																	aT[ay[JB]] = true;
																	aN = 34;
																end;
															end;
														end;
													end;
												end;
											else
												if aN <= 39 then
													if aN <= 36 then
														if aN <= 34 then
															if aN == 34 then
																aT[ay[Jj]] = true;
																aN = 35;
															end;
														else
															if aN <= 35 then
																if aN == 35 then
																	aT[ay[Jg]] = true;
																	aN = 36;
																end;
															else
																if aN == 36 then
																	aT[ay[U]] = true;
																	aN = 37;
																end;
															end;
														end;
													else
														if aN <= 37 then
															if aN == 37 then
																aT[ay[Js]] = true;
																aN = 38;
															end;
														else
															if aN <= 38 then
																if aN == 38 then
																	aT[ay[Js][z]] = true;
																	aN = 39;
																end;
															else
																if aN == 39 then
																	aT[ay[Js][B]] = true;
																	aN = 40;
																end;
															end;
														end;
													end;
												else
													if aN <= 42 then
														if aN <= 40 then
															if aN == 40 then
																aT[ay[Js][Jc]] = true;
																aN = 41;
															end;
														else
															if aN <= 41 then
																if aN == 41 then
																	ah = function(a, ...)
																			local p;
																			local l;
																			local d;
																			local C;
																			local P;
																			local F = yK.unpack or KM;
																			local function f(...)
																				return { n = G("#", ...), ... };
																			end;
																			local function D(p, l, d, C, F, ...)
																				if p > 50469.5 then
																					if 68937 > p then
																						if p == 60568 then
																							if not a[11953363] and d <= 3 then
																								C = aD and aD(a[9653459] or 0) or {};
																								if d == 0 then
																									P = f(C);
																									return nil, l, d, C, F, ...;
																								end;
																								local p, D, R = ...;
																								local K = l[1];
																								if K < 0 then
																									C[-K] = { p };
																								else
																									C[K] = p;
																								end;
																								if d >= 2 then
																									local a = l[2];
																									if a < 0 then
																										C[-a] = { D };
																									else
																										C[a] = D;
																									end;
																								end;
																								if d == 3 then
																									local a = l[3];
																									if a < 0 then
																										C[-a] = { R };
																									else
																										C[a] = R;
																									end;
																								end;
																							else
																								local p = aR(...);
																								C = aD and aD(a[9653459] or 0) or {};
																								for a = 1, d, 1 do
																									local d = l[a];
																									local P = p[a];
																									if d < 0 then
																										C[-d] = { P };
																									else
																										C[d] = P;
																									end;
																								end;
																								F = { [-3844885] = 0 };
																								if a[11953363] then
																									local a = d + 1;
																									if p[-3844885] > d then
																										F[-3844885] = p[-3844885] - d;
																									end;
																									for l = 1, F[-3844885], 1 do
																										F[l] = p[(a + l) - 1];
																									end;
																								end;
																								p = nil;
																							end;
																							return 27535, l, d, C, F, ...;
																						end;
																					else
																						if p == 77306 then
																							l = a[14504425];
																							return 40371, l, d, C, F, ...;
																						end;
																					end;
																				else
																					if p > 33953 then
																						if p == 40371 then
																							d = l and #l or 0;
																							return 60568, l, d, C, F, ...;
																						end;
																					else
																						if p == 27535 then
																							P = f(C, F);
																							return nil, l, d, C, F, ...;
																						end;
																					end;
																				end;
																			end;
																			local R = 77306;
																			while R do
																				R, p, l, d, C = D(R, p, l, d, C, ...);
																			end;
																			if P then
																				return F(P, 1, P.n);
																			end;
																		end;
																	aN = 42;
																end;
															else
																if aN == 42 then
																	aG = function(a, p, l)
																			local d;
																			local C;
																			local P = yK.unpack or KM;
																			local function F(...)
																				return { n = G("#", ...), ... };
																			end;
																			local function f(P)
																				if P > 23904 then
																					if P < 47257.5 then
																						if P == 37624 then
																							if Je and JA then
																								d = function(...)
																										local l;
																										local C;
																										local P;
																										local F, f;
																										local D;
																										local R = yK.unpack or KM;
																										local function K(...)
																											return { n = G("#", ...), ... };
																										end;
																										local function x(l, C, P, F, f, R, ...)
																											if l < 48596.5 then
																												if 30937 > l then
																													if l < 10619.5 then
																														if l == 6729 then
																															F[4] = nil;
																															return 39769, C, P, F, f, R, ...;
																														end;
																													else
																														if l < 21969.5 then
																															if l == 14510 then
																																C[V] = P + 1;
																																return 55613, C, P, F, f, R, ...;
																															end;
																														else
																															if l == 29429 then
																																C = ao();
																																return 99022, C, P, F, f, R, ...;
																															end;
																														end;
																													end;
																												else
																													if 36107 > l then
																														if l == 32445 then
																															F[3] = a;
																															return 6729, C, P, F, f, R, ...;
																														end;
																													else
																														if l > 40674.5 then
																															if l == 41580 then
																																F[1] = false;
																																return 84230, C, P, F, f, R, ...;
																															end;
																														else
																															if l == 39769 then
																																F[5] = nil;
																																return 14510, C, P, F, f, R, ...;
																															end;
																														end;
																													end;
																												end;
																											else
																												if 78098 > l then
																													if l < 60351.5 then
																														if l == 55613 then
																															f, R = ah(a, ...);
																															return 65090, C, P, F, f, R, ...;
																														end;
																													else
																														if l > 68838.5 then
																															if l == 72587 then
																																F = C[P + 1];
																																return 83609, C, P, F, f, R, ...;
																															end;
																														else
																															if l == 65090 then
																																D = K(am(a, p, F, f, R, C, P));
																																return nil, C, P, F, f, R, ...;
																															end;
																														end;
																													end;
																												else
																													if l < 83919.5 then
																														if l == 83609 then
																															if not F then
																																F = {};
																																C[P + 1] = F;
																															end;
																															return 41580, C, P, F, f, R, ...;
																														end;
																													else
																														if l < 91626 then
																															if l == 84230 then
																																F[2] = d;
																																return 32445, C, P, F, f, R, ...;
																															end;
																														else
																															if l == 99022 then
																																P = C[V];
																																return 72587, C, P, F, f, R, ...;
																															end;
																														end;
																													end;
																												end;
																											end;
																										end;
																										local S = 29429;
																										while S do
																											S, l, C, P, F, f = x(S, l, C, P, F, f, ...);
																										end;
																										if D then
																											return R(D, 1, D.n);
																										end;
																									end;
																								if l ~= aZ then
																									JA(d, l);
																								end;
																							else
																								d = function(...)
																										local C;
																										local P;
																										local F;
																										local f, D;
																										local R;
																										local K = yK.unpack or KM;
																										local function x(...)
																											return { n = G("#", ...), ... };
																										end;
																										local function S(C, P, F, f, D, K, ...)
																											if C < 37415.5 then
																												if C > 5723 then
																													if 8444.5 > C then
																														if C == 7511 then
																															F = P[V];
																															return 3935, P, F, f, D, K, ...;
																														end;
																													else
																														if C < 19012 then
																															if C == 9378 then
																																f[3] = a;
																																return 3340, P, F, f, D, K, ...;
																															end;
																														else
																															if C == 28646 then
																																D, K = ah(a, ...);
																																return 46185, P, F, f, D, K, ...;
																															end;
																														end;
																													end;
																												else
																													if 2361.5 > C then
																														if C == 1383 then
																															f[1] = l;
																															return 83302, P, F, f, D, K, ...;
																														end;
																													else
																														if 3637.5 > C then
																															if C == 3340 then
																																f[4] = nil;
																																return 65345, P, F, f, D, K, ...;
																															end;
																														else
																															if C == 3935 then
																																f = P[F + 1];
																																return 92841, P, F, f, D, K, ...;
																															end;
																														end;
																													end;
																												end;
																											else
																												if C < 61339 then
																													if 51135 > C then
																														if C == 46185 then
																															R = x(am(a, p, f, D, K, P, F));
																															return nil, P, F, f, D, K, ...;
																														end;
																													else
																														if C < 56709 then
																															if C == 56085 then
																																P = ao();
																																return 7511, P, F, f, D, K, ...;
																															end;
																														else
																															if C == 57333 then
																																P[V] = F + 1;
																																return 28646, P, F, f, D, K, ...;
																															end;
																														end;
																													end;
																												else
																													if C > 74323.5 then
																														if C < 88071.5 then
																															if C == 83302 then
																																f[2] = d;
																																return 9378, P, F, f, D, K, ...;
																															end;
																														else
																															if C == 92841 then
																																if not f then
																																	f = {};
																																	P[F + 1] = f;
																																end;
																																return 1383, P, F, f, D, K, ...;
																															end;
																														end;
																													else
																														if C == 65345 then
																															f[5] = nil;
																															return 57333, P, F, f, D, K, ...;
																														end;
																													end;
																												end;
																											end;
																										end;
																										local o = 56085;
																										while o do
																											o, C, P, F, f, D = S(o, C, P, F, f, D, ...);
																										end;
																										if R then
																											return K(R, 1, R.n);
																										end;
																									end;
																							end;
																							return 10184;
																						end;
																					else
																						if P == 56891 then
																							C = F(d);
																							return nil;
																						end;
																					end;
																				else
																					if P == 10184 then
																						aH[d] = a;
																						return 56891;
																					end;
																				end;
																			end;
																			local D = 37624;
																			while D do
																				D = f(D);
																			end;
																			if C then
																				return P(C, 1, C.n);
																			end;
																		end;
																	aN = 43;
																end;
															end;
														end;
													else
														if aN <= 43 then
															if aN == 43 then
																ar = Je and Je(1) or l or T;
																aN = 44;
															end;
														else
															if aN <= 44 then
																if aN == 44 then
																	ab = aG(a[1], {}, ar);
																	aN = 45;
																end;
															else
																if aN == 45 then
																	return ab(...);
																end;
															end;
														end;
													end;
												end;
											end;
										end;
										if aN == 0 then
											break;
										end;
									end;
								end))(U({
									{
										{ 0X21, 0x1, 28 },
										{
											36,
											0x7,
											0X25,
											0x1,
										},
										{ 0x4, 0x2, 78 },
										{
											0X1D,
											0X3,
											0X2b,
											1,
										},
										{ 43, 0x2, 0X5 },
										{ 0x27, 1, 5 },
										{ 44, 0X1, 1 },
										{ 6, 1, 0xb },
										{ 28, 2, 0X15 },
										{
											27,
											1,
											38,
											1,
										},
										{ 46, 0x2, 2 },
										{ 33, 0x2, 6 },
										{
											0X17,
											0x8,
											40,
											0X1,
										},
										{ 0X11, 0X19, 0X13 },
										{
											0X24,
											0Xa,
											42,
											1,
										},
										{
											26,
											0x1,
											0x12,
											0x1,
										},
										{ 3, 11, 0x5 },
										{ 48, 0x40, 41 },
										{ 0XB, 0x934cD3, 23 },
										{ 0X6, 2, 0x14 },
										{ 17, 26, 20 },
										{ 0Xe, 5, 0X1d },
										{ 3, 0xd, 0X6 },
										{ 0x12, 0x2011a4, 0X1 },
										{ 0x17, 1, 82 },
										{ 48, 24, 33 },
										{ 15, 0x4, 6 },
										{ 0XB, 14467841, d[l(p(53091), 0x7aC4cfb198f)] },
										{ 19, 1, 1 },
										{
											0XB,
											0XDD51E9,
											22,
											1,
										},
										{ 0xF, 2, 1 },
										{ 14, 1, 0x41 },
										{ 0X10, 0x1, 0x3 },
										{ 35, 0x2, 0x7 },
										{ 10, 2, 0x30 },
										{ 48, 57, 39 },
										{ 0x8, 0x9, 0 },
										{ 14, 3, 0x10 },
										{
											0x21,
											0X6,
											0x15,
											1,
										},
										{ 48, 25, 34 },
									},
									{
										{
											0X17,
											0X4,
											0x9,
											1,
										},
										{ 20, 2, 4 },
										{
											0X24,
											0X5,
											25,
											1,
										},
										{ 0x30, 13, 0x1c },
										{ 0xd, 2, 0x7 },
										{ 0X3, 0x1C, 0xa },
										{ 37, 0x1, 0Xe },
										{ 0x10, 0X2, 0X1 },
										{ 3, 5, 4 },
										{ 35, 0X1, 1 },
										{ 0x23, 4, 0xb },
										{
											41,
											0x1,
											0X23,
											1,
										},
										{ 48, 0x8, 24 },
										{ 34, 3, 0X10 },
										{
											0x1d,
											8,
											41,
											0x1,
										},
										{ 8, 3, d[l(p(53078), 33907056230607)] },
										{ 0xf, 0x3, 0 },
										{ 4, 0x4, 0x49 },
										{ 28, 0X1, 22 },
										{ 0X19, 0x1, 0x11 },
										{
											36,
											9,
											0X2f,
											0X1,
										},
										{
											36,
											2,
											0X27,
											0X1,
										},
										{ 12, 1, 0x11 },
										{ 17, 19, 0x12 },
										{
											33,
											7,
											3,
											0x1,
										},
										{
											23,
											0X7,
											0x30,
											0x1,
										},
										{
											23,
											5,
											0x4,
											0x1,
										},
										{
											11,
											2740438,
											1,
											0X1,
										},
										{ 0X13, 0x2, 0x3 },
										{ 0X2C, 0x5, 2 },
										{ 0x20, 0x3, 0X14 },
										{
											0x1D,
											6,
											5,
											1,
										},
										{ 43, 0X7, 27 },
										{ 0X2b, 0X4, 24 },
										{ 0x2B, 1, 65 },
										{ 17, 10, 15 },
										{
											0X21,
											4,
											15,
											1,
										},
										{ 14, 2, 0x5 },
										{ 0xD, 0X1, 0x1 },
										{ 0X22, 1, 0x41 },
									},
									{
										{ 48, 1, 0x1 },
										{ 0Xd, 5, 0x3 },
										{
											0X24,
											6,
											0x6,
											1,
										},
										{
											38,
											14504425,
											0x2E,
											0x1,
										},
										{ 0xB, 0x2011a4, 13 },
										{
											36,
											1,
											0x18,
											1,
										},
										{ 18, 0x934Cd3, 20 },
										{
											0x5,
											1,
											0X14,
											1,
										},
										{
											29,
											7,
											0x11,
											1,
										},
										{ 3, 19, 0X7 },
										{
											0X12,
											4875535,
											27,
											0x1,
										},
										{ 0Xa, 1, 0x15 },
										{
											0X17,
											0X6,
											0X24,
											0X1,
										},
										{
											30,
											0x1,
											44,
											0X1,
										},
										{ 42, 0x1, 0XA },
										{ 0X8, 0x6, d[l(p(0XCf99), 28948425610812)] },
										{ 18, 14467841, d[l(p(53114), 0x15a4F7b6842D)] },
										{ 45, 2, 0X6 },
										{ 0X19, 0x2, 0X10 },
										{ 14, 7, 0xF },
										{
											33,
											0x3,
											14,
											1,
										},
										{ 24, 1, 0X4 },
										{
											23,
											3,
											34,
											0x1,
										},
										{
											0x21,
											0x5,
											32,
											1,
										},
										{
											0X15,
											0X1,
											31,
											1,
										},
										{
											36,
											8,
											7,
											1,
										},
										{ 0X17, 0X2, 7 },
										{ 0X22, 5, 0X58 },
										{ 0X22, 0X6, 30 },
										{ 0X23, 5, 0x2 },
										{ 18, 0xb664D3, true },
										{ 0x11, 0xB, 0X10 },
										{ 22, 2, 2 },
										{
											5,
											2,
											28,
											0X1,
										},
										{ 20, 0X1, 0x3 },
										{ 26, 2, 0xA27849 },
										{ 0x2b, 0X5, 0x33 },
										{ 0XD, 0x3, 0x2 },
										{ 0x9, 3, 0 },
										{ 24, 0x2, 5 },
									},
									{
										{ 0x1D, 0X2, 0X6 },
										{ 0X11, 0X11, 0X11 },
										{ 0xE, 6, 21 },
										{ 0x10, 3, 0 },
										{ 17, 0X1, 14 },
										{
											38,
											0x886304,
											33,
											0X1,
										},
										{ 19, 0x3, 7 },
										{ 0x8, 5, d[l(p(53155), 28714552336430)] },
										{ 0x11, 0x2B, 21 },
										{
											0x12,
											0x886304,
											23,
											1,
										},
										{ 0X30, 17, 31 },
										{ 8, 2, 1 },
										{
											38,
											2740438,
											19,
											0X1,
										},
										{
											0x5,
											0x3,
											0x2,
											0x1,
										},
										{ 0X2d, 0X1, 0X1 },
										{ 0X30, 0x3a, 40 },
										{ 17, 0x30, 0x18 },
										{ 38, 9653459, 0x13 },
										{ 0X8, 0x1, 4 },
										{ 0x16, 1, 1 },
										{ 0X26, 0Xdcc301, d[l(p(0XCf84), 0X130d3C8155f8)] },
										{ 9, 0X1, 0 },
										{ 0x30, 78, 43 },
										{ 7, 1, 0X5 },
										{ 0x8, 7, d[l(p(53128), 0x86A13130569)] },
										{ 34, 4, 31 },
										{ 0xa, 0X4, 0X18 },
										{ 0x9, 4, -1 },
										{
											0X21,
											8,
											0X1e,
											0x1,
										},
										{ 0xa, 3, 0X17 },
										{ 14, 4, 18 },
										{ 0x30, 0X2f, 0x25 },
										{ 0X8, 10, d[l(p(0xCf9d), 0X1b139788450c)] },
										{ 0x30, 0X12, 0x20 },
										{ 2, 0x1, 0x12 },
										{ 0x4, 3, 0X14 },
										{ 0X1, 2, 0 },
										{ 32, 0X1, 0x11 },
										{
											40,
											0X1,
											0XD,
											0X1,
										},
										{ 7, 0X2, 0X8 },
									},
									{
										{ 0X2B, 6, 26 },
										{ 0x10, 4, 0X9 },
										{ 48, 0X3, 2 },
										{ 2, 2, 15 },
										{ 0x20, 0X2, 28 },
										{
											0X12,
											2740438,
											8,
											1,
										},
										{
											0x24,
											4,
											0XC,
											1,
										},
										{ 32, 0x4, 14 },
										{ 0x22, 0x7, 0X53 },
										{ 0x26, 0X2011A4, 0X2 },
										{ 0x25, 0x2, 0Xb },
										{ 31, 1, 12 },
										{ 0X2B, 3, 16 },
										{ 0x30, 0XA, 0X1b },
										{ 39, 0X2, 0X4 },
										{ 48, 16, 29 },
										{ 0X4, 0X1, 21 },
										{ 9, 2, 1 },
										{ 13, 0X4, 14 },
										{ 0x2C, 2, 0X7 },
										{
											11,
											8938244,
											0X1D,
											0X1,
										},
										{ 0x2e, 0x1, 0X1 },
										{ 0X13, 4, 11 },
										{ 48, 0X4, 10 },
										{
											29,
											4,
											0x10,
											1,
										},
										{
											0X1b,
											0x2,
											0Xb,
											1,
										},
										{ 0x3, 0x4, 0x3 },
										{ 35, 0X3, 2 },
										{ 0x1, 1, 1 },
										{
											0x24,
											3,
											0X2d,
											1,
										},
										{ 0xf, 0x1, 3 },
										{ 48, 7, 13 },
										{ 0x2C, 0x3, 0X2 },
										{ 0X30, 0X28, 35 },
										{
											0x1d,
											5,
											0xa,
											1,
										},
										{ 0x2c, 0X4, 0X9 },
										{ 0X8, 0x4, d[l(p(0XCf6c), 0X1B1807F12735)] },
										{ 34, 2, 5 },
										{ 0x8, 8, d[l(p(0Xcf57), 26315338717508)] },
										{ 29, 0X1, 48 },
									},
								}, 0x30, 26), Q, Q() or _ENV, w, KM or yK[d[l(p(53152), 0X1900a515117d)]], N, Z, H, G, X, { [1] = G(d[l(p(53082), 4528050457876)], ...), ... }, ri, ...);
							end;
						end;
					end;
				end;
			end;
			if s == 0 then
				break;
			end;
		end;
	end, a = function(p)
		return function(l)
			setfenv(p[a], setmetatable(l, { __index = _G }));
			return function(...)
				return p[a](...);
			end;
		end;
	end }):a())({
	T = _G,
	h = assert,
	M = coroutine,
	Y = debug,
	N = error,
	Q = getfenv,
	Z = getmetatable,
	I = ipairs,
	L = load,
	O = loadstring,
	q = math,
	X = newproxy,
	u = next,
	W = pcall,
	G = select,
	w = setfenv,
	H = setmetatable,
	J = string,
	yK = table,
	ri = tonumber,
	aE = tostring,
	ow = type,
	KM = unpack,
	MH = xpcall,
}))(...);