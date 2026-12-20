-- obfuscated by Prometheus0x5b
local I = newproxy();
return ((({ [I] = function(...)
		local I;
		local function y(y)
			local f;
			local o = sY.unpack or io;
			local function c(...)
				return { n = W("#", ...), ... };
			end;
			local function V(o)
				if o == 0xf56D then
					f = c(I[y + 1364]);
					return nil;
				end;
			end;
			local C = 0XF56d;
			while C do
				C = V(C);
			end;
			if f then
				return o(f, 0X1, f.n);
			end;
		end;
		local f, o;
		local c;
		local V;
		local C;
		local P;
		local n;
		local function A(I)
			local y;
			local f = sY.unpack or io;
			local function o(...)
				return { n = W("#", ...), ... };
			end;
			local function c(f)
				if f == 0x6C4B then
					y = o(((I * 1664525 + 1013904223)) % 4294967296);
					return nil;
				end;
			end;
			local V = 27723;
			while V do
				V = c(V);
			end;
			if y then
				return f(y, 1, y.n);
			end;
		end;
		local function k(I, y, f)
			local o;
			local c;
			local V;
			local C = sY.unpack or io;
			local function n(...)
				return { n = W("#", ...), ... };
			end;
			local function k(o, c, C)
				if o < 0xD379 then
					if o > 343915e-1 then
						if o == 0x93c1 then
							c = (((((P * 0X9e3779b1) % 4294967296 + I * 0X9e37) + y * 0x61) + f)) % 0X100000000;
							return 0X78Ee, c, C;
						end;
					else
						if o == 0x78ee then
							C = {};
							return 0X15029, c, C;
						end;
					end;
				else
					if o < 78253 then
						if o == 0X11331 then
							V = n({
									((C[1] % 0X40000)) * 0x2 + 0x1,
									C[0X2] % 262144,
									C[3] % 0x10000,
									((C[4] % 262144)) * 0x2 + 1,
									C[5] % 0x400,
									C[6],
									C[0X7],
								});
							return nil, c, C;
						end;
					else
						if o == 0X15029 then
							for I = 1, 0x7, 1 do
								c = A(c);
								C[I] = c;
							end;
							return 70449, c, C;
						end;
					end;
				end;
			end;
			local U = 0X93C1;
			while U do
				U, o, c = k(U, o, c);
			end;
			if V then
				return C(V, 0X1, V.n);
			end;
		end;
		local function U(I, y)
			local f;
			local o;
			local c;
			local V = sY.unpack or io;
			local function C(...)
				return { n = W("#", ...), ... };
			end;
			local function P(f, o, V)
				if f < 0X122c3 then
					if f > 549825e-1 then
						if 0XFB60 > f then
							if f == 0xe113 then
								y[1] = y[0x1] + #I[3898373];
								return 95071, o, V;
							end;
						else
							if f == 71085 then
								o = I[8732370];
								return 0X1377c, o, V;
							end;
						end;
					else
						if f == 52346 then
							V = I[0XDD51e9];
							return 0x12fD9, o, V;
						end;
					end;
				else
					if f < 787625e-1 then
						if f == 0X12fd9 then
							if V then
								for I = 0X1, #V, 0x1 do
									U(V[I], y);
								end;
							end;
							return nil, o, V;
						end;
					else
						if f < 874055e-1 then
							if f == 0X1377C then
								if not o then
									c = C();
									return nil, o, V;
								end;
								return 0xE113, o, V;
							end;
						else
							if f == 95071 then
								y[2] = y[2] + o[1];
								return 0XCC7A, o, V;
							end;
						end;
					end;
				end;
			end;
			local n = 0x115aD;
			while n do
				n, f, o = P(n, f, o);
			end;
			if c then
				return V(c, 1, c.n);
			end;
		end;
		local function s(I, c, V)
			local P;
			local A;
			local k;
			local U, e, F, K, i, b;
			local z, t, p, j, l;
			local S;
			local E;
			local B, d;
			local D;
			local x;
			local v = sY.unpack or io;
			local function R(...)
				return { n = W("#", ...), ... };
			end;
			local function g(P, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v)
				if 521125e-1 > P then
					if P > 23015 then
						if 384935e-1 > P then
							if P < 309955e-1 then
								if P == 30941 then
									for I = 0x1, U, 1 do
										local c, V = {}, 0;
										for P = 0x1, #z, 1 do
											local n = z[P];
											local A, U = 0, 0X1;
											for c = 0X1, n[3], 1 do
												V = V + 1;
												local P, s = 24, 4;
												if c == n[3] then
													P, s = n[4], n[0X5];
												end;
												local e = 0x2 ^ P;
												local F = 0;
												for I = 0x1, s, 1 do
													F = F * 0x40 + C[u[f[o(y(-0x53B), 0X22783558f98)]](k, D)];
													D = D + 1;
												end;
												local K = ((((E * t + B * p) + I * j) + V * S)) % 0x100000000;
												local i = K % 0x4000000;
												local b = ((i * i)) % 4294967296;
												E = (((b + B) + I)) % 4294967296;
												B = (((K + E) + V)) % 0X100000000;
												A = A + ((((F - ((E * l + B)) % e)) % e)) * U;
												U = U * 0x1000000;
											end;
											for I = n[0x1], n[2], 0x1 do
												local y = e[I];
												local f = A % y;
												A = ((A - f)) / y;
												c[I] = f;
											end;
										end;
										local P = {};
										P[0x1] = c[1] + 0x1;
										local A, U = c[0x2], c[3];
										for I = 1, A, 1 do
											local y = c[0X3 + I];
											local f = n[I];
											if U % 2 == 1 then
												P[f] = i[(y - K[I]) + 1];
											else
												P[f] = y + F[I];
											end;
											U = ((U - U % 2)) / 2;
										end;
										local s = b[I];
										if s then
											P[0X4A650F] = s;
										end;
										d[I] = P;
									end;
									return 0x17a1F, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
								end;
							else
								if P == 31050 then
									E = ((V[0x6] + c * 7919)) % 0x100000000;
									return 0X140E8, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
								end;
							end;
						else
							if P > 484605e-1 then
								if P == 0xc728 then
									t, p, j, l, S = V[0X1], V[2], V[3], V[4], V[5];
									return 0X794a, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
								end;
							else
								if P == 45937 then
									I[0X853Ed2] = nil;
									return 0x145D4, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
								end;
							end;
						end;
					else
						if P < 104385e-1 then
							if P == 9802 then
								if v then
									for I = 0x1, #v, 1 do
										c = s(v[I], c + 0x1, V);
									end;
								end;
								return 15089, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
							end;
						else
							if P > 0X331a then
								if P == 0X3af1 then
									x = R(c);
									return nil, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
								end;
							else
								if P == 11075 then
									k = I[3898373];
									return 89331, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
								end;
							end;
						end;
					end;
				else
					if P > 0x1435E then
						if P < 86467 then
							if P < 835075e-1 then
								if P == 0X145d4 then
									v = I[14504425];
									return 9802, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
								end;
							else
								if P == 83603 then
									e, F, K, i, b, z = A[3], A[0x4], A[5], A[6], A[0x7], A[8];
									return 0xC728, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
								end;
							end;
						else
							if 0X16b89 > P then
								if P == 0x15cF3 then
									U = A[1];
									return 83603, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
								end;
							else
								if P == 96799 then
									I[3898373] = d;
									return 0Xb371, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
								end;
							end;
						end;
					else
						if P < 803915e-1 then
							if 662145e-1 > P then
								if P == 53241 then
									A = I[0X853Ed2];
									return 81595, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
								end;
							else
								if P == 79188 then
									d, D = {}, 0x1;
									return 0x78dd, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
								end;
							end;
						else
							if 818735e-1 > P then
								if P == 0X13EbB then
									if not A then
										x = R(c);
										return nil, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
									end;
									return 0X2B43, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
								end;
							else
								if P == 0x140e8 then
									B = ((V[0x7] + c * 104729)) % 4294967296;
									return 0x13554, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D, v;
								end;
							end;
						end;
					end;
				end;
			end;
			local a = 0xCFF9;
			while a do
				a, P, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D = g(a, P, A, k, U, e, F, K, i, b, z, t, p, j, l, S, E, B, d, D);
			end;
			if x then
				return v(x, 1, x.n);
			end;
		end;
		local function e(I, y, f)
			local o;
			local c;
			local V;
			local C;
			local P = sY.unpack or io;
			local function n(...)
				return { n = W("#", ...), ... };
			end;
			local function A(o, c, V, P)
				if o > 374335e-1 then
					if o < 681545e-1 then
						if 0xd35a > o then
							if o == 0xa32d then
								C = n(V);
								return nil, c, V, P;
							end;
						else
							if o == 66439 then
								c = {};
								return 0X1207e, c, V, P;
							end;
						end;
					else
						if o > 71862 then
							if o == 0x1207E then
								for I = 1, y, 1 do
									c[I] = {};
								end;
								return 0x4543, c, V, P;
							end;
						else
							if o == 69870 then
								U(V[0X1], P);
								return 0x656D, c, V, P;
							end;
						end;
					end;
				else
					if o > 0x5558 then
						if o > 295295e-1 then
							if o == 33094 then
								V = c[f];
								return 7956, c, V, P;
							end;
						else
							if o == 0X656d then
								s(V[1], 0x1, k(P[1], P[2], V[2]));
								return 0xA32d, c, V, P;
							end;
						end;
					else
						if 128435e-1 > o then
							if o == 7956 then
								P = { 0, 0 };
								return 69870, c, V, P;
							end;
						else
							if o == 17731 then
								for y = 0x1, #I, 0x1 do
									local f = I[y];
									for I = 1, #f, 0X1 do
										local y = f[I];
										local o = y[0X3];
										if y[4] then
											o = c[o];
										end;
										c[y[1]][y[0x2]] = o;
									end;
									I[y] = nil;
								end;
								return 0X8146, c, V, P;
							end;
						end;
					end;
				end;
			end;
			local e = 66439;
			while e do
				e, o, c, V = A(e, o, c, V);
			end;
			if C then
				return P(C, 0X1, C.n);
			end;
		end;
		local F = 0x1;
		while true do
			if F <= 0x5 then
				if F <= 2 then
					if F <= 0x1 then
						if F == 1 then
							I = {
									"z20gSj)\'(3#SRsUHY_9",
									"^J9==",
									"^KEsYDLjcTF0C9PqMQ+pXVeOV4SoZXKAGMGS11JD=",
									"^6J3WppJDyl==",
									"^SNiRi1qN",
									"^yjYBJuQ=",
									"zn/",
									"^n+D5",
									"zsA^+&GPC5ACq$fuRGH0XF^-SV5QRRPaM54mT>/e6q,N9A%kj(YR@]`K2M@61",
									"^ZdKBXPdZ+vI7TZMqC0vfO/T2ONDcxzZehI4cUzLpI6sfGnA9/aR3eDuR",
									"zHTp7A<A!)$>IZQ4",
									"z5S#C\"",
									"zj<QW^em",
									"z-Z_U<GR(6`n*k8!QB@\\IC=d+`qt",
									"zIj!ek7t;L\"[\\7G>`;AA)IEqQrO$;\\Tn^jsBtW^",
									"zE.ZY$*M",
									"z[<L^2",
									"z:P",
									"^Hw+Tv6uVC5==",
									"zF_6:f\"fSA2[9W",
									"zApAoW",
									"^/l==",
									"z#GO]kQb^R%/QOM`Q/I+Hd1saRn^G,",
									"zLF.1OM)+(4",
									"^osDBHHvU",
									"zK7`s.JVddL",
									"za3ff+>^",
									"^lFx7",
									"zsIMo3",
									"^eU==",
									"^65FW",
									"z;$?$",
									"^aoTb0w5yufw=",
									"z&T3Q^",
									"z)tIq2H\'!",
									"z1`MT:,5G",
									"zM&",
									"^NRX8q7am",
									"^DrAbDr/8",
									"^bchC",
									"^hXpBsZC=",
									"^gRAFsXGx6U==",
									"zNo8\\?.\'a",
									"^b+cr1L06Xm6ZKXUxVxAkT/6nW5==",
									"^s5==",
									"zern420LH?UOk>8gIBEq;C;R/n`iSt_=q;fa4s0<4",
									"zW8?hck-&Ej$_8QBdUe!dl/WNbTKqQGq4.IP\\[k0p,,&2/\"ajB#15eTm",
									"^5ZAkC9==",
									"^OLfw5nxi1fVPM33V2S+ELaoVbRj3KHDxORHUhHFHoma4DgG8K5wcxWRcdT8JKI1N1YtTOyCnblf5dOZUvXIZ4UmVqLxv5CyzFqej",
									"^/z1XWcs6",
									"^gRAPhgGuyi/TsiO=",
									"^I5==",
									"z@X)o)+&)$",
									"^Tmd6Ot3ph7DDQvQZ17CeUU==",
									"^XH5=",
									"z%XFD0",
									"^/G9/",
									"^8DWvyBI=",
									"zBdKU(q/KJEPb3TtJsAnsg\\B*FGAiA0;R)!1ImCYE1#MqMjqL_K2jU.CS;[DJArED#)q@lIO\\iEC^I;H4",
									"^Druut9==",
									"^TKcBTctoyg6c9mUXQ3hiRgD=",
									"zl9,u/*e%HB)f",
									"zp\"",
									"z6Ds`*u1M$",
									"z)-8gL,\"E",
									"^QIP5Bl==",
									"^AWTEumC=",
									"^fhEQsbl=",
									"zoBOm1HgGk]MY@\"*__.SE!j3b@;%rc7BjaRP,ZdZ#j(=BtP9ojV@@",
									"z3uPk9\'j8IU",
									"zrE]6!uBLpSN8dQGO8$&b0[]l$\\6d)4>Cm",
									"^oUlAU1Cj",
									"z=$R.)l1",
									"^7yOB+NY/L5==",
									"^wU==",
									"^q/VC5TId",
									"zA_r*hI:R!9:h@",
									"zt\\rGT1.]_",
									"^LoJDZCbh",
									"zt\"PVrgt",
									"z2mLj4]Cik1BL_Qo)m&iZF@[uVG1^:d%`?",
									"^zHC96l==",
									"zEqic,G:V_JYrkp-kmc3`\"9Zr8Wb(b$_.=EF+7RG!P]IPUGo(Uq\"7MbGCG\\)u@oX",
									"^NPRY",
									"zH#>s+4H",
									"^",
									"zsa]4;\\K",
									"zjGG(3u_tLMQ<Wl?CE/jDNEh.QL,m9C(RL)9PpC6(+<f*Sj%`HjJ[ac6S*kW5.N(j1#53a\'F3]QL=ndQ^ql5<%\\j?h/@S=.=gr/e_@#X2NC%;%KTujHEc;HN4.U9Do]6?fdLdq/kpXnL>_=X@GQ)\'*IPL_4<_+;@Z]6`5B;X/hn#1tOS=i57pTKj0u##)%^^X<SpJU<REus9[ocK.\":kO2XR6WR;e&BX/SCiClO1`oMdYYqY6Li)=>9rWUiS$)sR9#LRsM6RZl\"XT22r\'<V5H\"f[Q2=37(O,^:QI,jL%dp(B-#Vc1U;Vr9TO`a)*]#)G%?hc/$84/PX@1*BehrQ@>44tUJ%;ZGGHh\\5g3kLo@?_\\l?&E8QpH&46Y!3XFp,R:a\\*7mFHL\"`:N!u!0bs>P3<o[Woho.AAnEL.bgkT10GIGGK#l_.#mfDSH`D+7,llhY`)]XZM^0GG=tV)VsoJQGh%?lE[beicbe\'*bAt%d=f\\F[(Eg-hEp6]\"\"RME+qmbF%il9%*iie.dfZTG=jdsCT-Y5@0<K\\dNuSJ1Yq#W0J3qk[Ot_$jG3YjJc:FiF]4GV>fG/bot1c5;G5&:\\g$(&-pVtH5p^@nPE/p7*bm##FS0!Bldc&l)eO(//&[\'\"UJnfl58po5-)&kiKV]e$MK?V]P,d[*%\\n/W$QKi[A%Q6ihs3#:d@XUs.J*;@reVR)#c1Pm7V]9;3CNR/?)Y:r$_9>/-U0G=_]4j.^7=;5p,oLF+3]ABpF[!D,/l[$*oOksM2[:Zk8ujL]TPYs]D9HZSP8PA4n&sN.C8jtg*GpDnU)_>5G7)OgJ5h>?C\'mVVnY1G=+l1(cF6\\>9>tgE?ck,W6@SFHg,F=ZHZ)qg5jW`,h0F5\"4*P\"rddrjB-3D(1BIrp6b3_^u3:`!)ut^0HK)7j34s/]1JsGc+E#4WS]?HpM)=)du^GR6:gd/Pl\'\"\"p",
									"zkA",
									"^vBvfetI=",
									"z%D&T3fr(",
									"^Ygjs/OmyglmE6l+k49==",
									"zrRaB4<\'",
									"^Y5boLcuOkctjGKu0WyLeEDaOnPhEYTo03ncj4XFoC4EyS0rD1lI5gR394JNJ1J7zNFgC",
									"zQ`ahJ",
									"^8UpZldiq",
									"zJf",
									"^baK2WZmQ0Uytqh4HzvR+il0HlU==",
									"zL)]XJ^,28l&&",
									"zF[M%_",
									"zNI",
									"^5wdz",
									"^19==",
								};
							F = 2;
						end;
					else
						if F == 2 then
							for y, f in N({ { 0x1, 0X67 }, { 1, 0X50 }, { 0x51, 103 } }) do
								while f[0x1] < f[2] do
									I[f[0X1]], I[f[2]], f[0X1], f[2] = I[f[0X2]], I[f[1]], f[0X1] + 0X1, f[2] - 0x1;
								end;
							end;
							F = 0X3;
						end;
					end;
				else
					if F <= 0X3 then
						if F == 3 then
							do
								local y = {
										F = 41,
										S = 22,
										l = 0x10,
										N = 1,
										y = 29,
										["/"] = 5,
										o = 0XE,
										I = 12,
										W = 0x12,
										c = 0X3E,
										["0"] = 31,
										M = 7,
										D = 0x18,
										["+"] = 57,
										X = 0X26,
										L = 0x2,
										v = 0X2a,
										["6"] = 0x1E,
										t = 28,
										a = 39,
										E = 43,
										Q = 56,
										G = 17,
										k = 51,
										["7"] = 35,
										H = 21,
										A = 0X3D,
										r = 0x36,
										O = 0X14,
										h = 25,
										m = 13,
										p = 49,
										K = 44,
										R = 53,
										T = 0x22,
										q = 11,
										C = 8,
										u = 0X21,
										f = 9,
										n = 0X24,
										J = 63,
										B = 47,
										V = 40,
										P = 0x2d,
										d = 0X3,
										i = 6,
										w = 0x3c,
										Y = 0x4,
										["3"] = 26,
										x = 0x25,
										["2"] = 0x13,
										e = 0X3b,
										g = 23,
										["8"] = 52,
										U = 0,
										Z = 0X37,
										b = 46,
										["1"] = 0x32,
										z = 0xF,
										j = 58,
										["4"] = 0XA,
										["9"] = 32,
										["5"] = 0x30,
										s = 27,
									};
								local f = {
										["8"] = 0x3d,
										m = 0X54,
										["1"] = 39,
										p = 33,
										["="] = 26,
										D = 9,
										["!"] = 34,
										q = 43,
										L = 25,
										[":"] = 20,
										g = 0X10,
										["7"] = 0X38,
										e = 53,
										["4"] = 13,
										M = 18,
										F = 31,
										E = 0x7,
										T = 0X1d,
										t = 60,
										["#"] = 0X16,
										P = 48,
										["-"] = 0x26,
										[">"] = 0X2E,
										h = 15,
										a = 0X52,
										["\""] = 36,
										k = 0x46,
										Y = 0x4D,
										J = 0x2,
										["&"] = 54,
										[","] = 0X47,
										s = 0X4c,
										["5"] = 41,
										u = 1,
										["?"] = 0x11,
										["9"] = 45,
										Z = 0x53,
										["."] = 0x31,
										o = 0Xc,
										_ = 11,
										H = 0X2a,
										["$"] = 24,
										W = 79,
										[";"] = 0x4,
										c = 0x28,
										d = 37,
										B = 23,
										["/"] = 14,
										R = 27,
										["@"] = 0,
										[")"] = 0X2F,
										n = 58,
										["0"] = 0X50,
										["+"] = 0X2c,
										A = 5,
										["["] = 55,
										["\'"] = 66,
										N = 0X45,
										["6"] = 0X34,
										r = 65,
										["3"] = 19,
										O = 0X3e,
										["<"] = 0X32,
										["`"] = 0X8,
										C = 59,
										i = 0X43,
										X = 68,
										["^"] = 78,
										["]"] = 0x39,
										l = 32,
										["%"] = 0X6,
										["*"] = 21,
										V = 73,
										f = 0X4B,
										U = 63,
										["2"] = 28,
										G = 0x51,
										S = 30,
										I = 0X23,
										["\\"] = 64,
										j = 74,
										b = 3,
										Q = 0xA,
										K = 51,
										["("] = 72,
									};
								local o = I;
								local c = sY.insert;
								local V = u.len;
								local C = u.char;
								local P = u.sub;
								local n = sY.concat;
								local A = bO;
								local k = q.floor;
								for I = 1, #o, 0X1 do
									local U = o[I];
									if A(U) == "string" then
										local A = P(U, 0X1, 1);
										if A == "^" then
											U = P(U, 0x2);
											local f = V(U);
											local A = {};
											local s = 0x1;
											local e = 0;
											local F = 0;
											while s <= f do
												local I = P(U, s, s);
												local o = y[I];
												if o then
													e = e + o * (0x40 ^ ((3 - F)));
													F = F + 0x1;
													if F == 4 then
														F = 0;
														local I = k(e / 0X10000);
														local y = k((e % 0x10000) / 256);
														local f = e % 256;
														c(A, C(I, y, f));
														e = 0;
													end;
												elseif I == "=" then
													c(A, C(k(e / 0x10000)));
													if s >= f or P(U, s + 1, s + 0X1) ~= "=" then
														c(A, C(k((e % 65536) / 256)));
													end;
													break;
												end;
												s = s + 0X1;
											end;
											o[I] = n(A);
										elseif A == "z" then
											U = P(U, 2);
											local y = V(U);
											local A = {};
											local s = 0x1;
											while s <= y do
												local I = (y - s) + 0x1;
												local o = I >= 0X5 and 0x5 or I;
												local V = 0;
												local n = o > 1;
												for I = 0, 0x4, 1 do
													local y;
													if I < o then
														local o = P(U, s + I, s + I);
														y = f[o];
														if not y then
															n = false;
															break;
														end;
													else
														y = 84;
													end;
													V = V * 0X55 + y;
												end;
												if n then
													local I = k(V / 0x1000000) % 0X100;
													local y = k(V / 65536) % 256;
													local f = k(V / 0x100) % 0x100;
													local P = V % 0x100;
													if o == 0X5 then
														c(A, C(I, y, f, P));
													elseif o == 0X4 then
														c(A, C(I, y, f));
													elseif o == 3 then
														c(A, C(I, y));
													elseif o == 2 then
														c(A, C(I));
													end;
												end;
												s = s + o;
											end;
											o[I] = n(A);
										end;
									end;
								end;
							end;
							F = 0x4;
						end;
					else
						if F <= 0X4 then
							if F == 4 then
								do
									local I = Z({}, { [y(-1345)] = function(I, f)
												local o;
												local c;
												local V = sY.unpack or io;
												local function C(...)
													return { n = W("#", ...), ... };
												end;
												local function P(o, V)
													if o < 0X7157 then
														if o == 5650 then
															c = C(V);
															return nil, V;
														end;
													else
														if 71889 > o then
															if o == 52380 then
																V = u[y(-0X52F)](f - 0X1);
																return 91398, V;
															end;
														else
															if o == 0X16506 then
																I[f] = V;
																return 5650, V;
															end;
														end;
													end;
												end;
												local n = 0xCC9c;
												while n do
													n, o = P(n, o);
												end;
												if c then
													return V(c, 1, c.n);
												end;
											end });
									local c = 0;
									local V = u[y(-0X52f)];
									local C = q[y(-0X542)];
									local P = 0x2;
									local n = {};
									local function A()
										local I;
										local y;
										local f;
										local o = sY.unpack or io;
										local function V(...)
											return { n = W("#", ...), ... };
										end;
										local function A(I, y, o)
											if 426295e-1 > I then
												if I < 303555e-1 then
													if I == 25034 then
														f = V(o);
														return nil, y, o;
													end;
												else
													if I == 0X8B5d then
														o = n[y];
														return 96871, y, o;
													end;
												end;
											else
												if 546535e-1 > I then
													if I == 0Xc1aE then
														if #n == 0 then
															c = ((c * 0xF1 + 14919154945133)) % 0X200000000000;
															repeat
																P = (P * 152) % 257;
															until P ~= 1;
															local I = P % 32;
															local y = 13 - ((P - I)) / 32;
															local f = (C(c / 0x2 ^ y) % 0X100000000) / 2 ^ I;
															local o = C((f % 0x1) * 0X100000000) + C(f);
															local V = o % 0x10000;
															local A = ((o - V)) / 0X10000;
															n = {
																	V % 0x100,
																	((V - V % 0x100)) / 0x100,
																	A % 256,
																	((A - A % 0X100)) / 0X100,
																};
														end;
														return 0XE94d, y, o;
													end;
												else
													if I < 78298 then
														if I == 59725 then
															y = #n;
															return 0x8B5d, y, o;
														end;
													else
														if I == 96871 then
															n[y] = nil;
															return 25034, y, o;
														end;
													end;
												end;
											end;
										end;
										local k = 49582;
										while k do
											k, I, y = A(k, I, y);
										end;
										if f then
											return o(f, 1, f.n);
										end;
									end;
									local k = {};
									f = Z({}, { [y(-1345)] = k, [y(-0X538)] = nil });
									function o(f, o)
										local V;
										local C;
										local U = sY.unpack or io;
										local function s(...)
											return { n = W("#", ...), ... };
										end;
										local function e(V, U)
											if 37825 > V then
												if V == 12616 then
													C = s(o);
													return nil, U;
												end;
											else
												if V > 74399 then
													if V == 0x14f04 then
														U = k;
														return 63034, U;
													end;
												else
													if V == 63034 then
														if (U[o]) then
															C = s(o);
															return nil, U;
														else
															n = {};
															local V = I;
															c = o % 0X200000000000;
															P = o % 255 + 2;
															local C = #f;
															local k = {};
															local s = 81;
															local e = u[y(-1287)];
															for I = 1, C, 0x1 do
																s = (((e(f, I) + A()) + s)) % 256;
																k[I] = V[s + 1];
															end;
															U[o] = sY[y(-0x544)](k);
														end;
														return 12616, U;
													end;
												end;
											end;
										end;
										local F = 0X14f04;
										while F do
											F, V = e(F, V);
										end;
										if C then
											return U(C, 1, C.n);
										end;
									end;
								end;
								F = 5;
							end;
						else
							if F == 0X5 then
								c = {
										f[o(y(-0X523), 0XFe04Ead0C82)],
										f[o(y(-0X549), 0xd30C3Bc43a5)],
										f[o(y(-1313), 0x1F65F8aa3325)],
										f[o(y(-0X51c), 0xcEe7bDf5E7d)],
										f[o(y(-0X519), 7133147104641)],
										f[o(y(-1288), 32101843698526)],
										f[o(y(-0X537), 32895892958684)],
										f[o(y(-0x50b), 0X1A3398379d69)],
										f[o(y(-0X4ee), 31754363081046)],
										f[o(y(-0x50A), 0Xa9e756C96e9)],
										f[o(y(-1292), 0xA4dcdCC3f69)],
										f[o(y(-1286), 20382664065993)],
										f[o(y(-1273), 32183536519726)],
										f[o(y(-1358), 26257700871521)],
										f[o(y(-1362), 0x2B4Fd960579)],
										f[o(y(-0X52d), 3262747322691)],
										f[o(y(-0X515), 0X488b45171dd)],
										f[o(y(-0x4F2), 0x1193aa6CDe6a)],
										f[o(y(-0X53E), 30095625547646)],
										f[o(y(-1347), 0x1024FC1A84e0)],
										f[o(y(-1303), 31771812537332)],
										f[o(y(-1343), 0x4F5BBcb2415)],
										f[o(y(-0x551), 20321468633275)],
										f[o(y(-0x501), 0x1895DD69b74C)],
										f[o(y(-0x4fB), 25783683229502)],
										f[o(y(-1352), 0x8d1823DaA8)],
										f[o(y(-1295), 23662533846740)],
										f[o(y(-0x50D), 0x349D849AF2d)],
										f[o(y(-1312), 0x1152E2cc69e5)],
										f[o(y(-0X534), 0X1cF96312b4DA)],
										f[o(y(-1289), 31218269674473)],
										f[o(y(-1326), 0X155418E4994)],
										f[o(y(-0x4F3), 18242533832305)],
										f[o(y(-0x514), 3111201867584)],
										f[o(y(-0x503), 0XbdE72f9Ed5a)],
										f[o(y(-0X535), 0xB9be80c4c53)],
										f[o(y(-1351), 0xc25E635Ad88)],
										f[o(y(-0x504), 0X83AB3D490CE)],
										f[o(y(-1357), 2850917743436)],
										f[o(y(-1298), 0X1C32c121cA93)],
										f[o(y(-0X4ED), 0xE50A272E429)],
										f[o(y(-0x54C), 9900743414982)],
										f[o(y(-1310), 0xCC00983d46e)],
										f[o(y(-1279), 0X2E724f22e57)],
										f[o(y(-0X4fd), 0xc2b599Dc3C6)],
										f[o(y(-1323), 24003060766622)],
										f[o(y(-1265), 12822197269174)],
										f[o(y(-1264), 14777386709291)],
										f[o(y(-0X4f8), 0x2DC5F270965)],
										f[o(y(-1302), 14837533153181)],
										f[o(y(-0X500), 0xA0D5126d563)],
										f[o(y(-1309), 16644655228091)],
										f[o(y(-0X550), 24571912003470)],
										f[o(y(-0X51F), 19698454873393)],
										f[o(y(-0X51b), 0X1a5EAa55739A)],
										f[o(y(-0X545), 9585509705996)],
										f[o(y(-0x518), 25736579964711)],
										f[o(y(-1282), 14824510753483)],
										f[o(y(-0x4Fa), 0X1EA46733a21b)],
										f[o(y(-0X526), 24135319926501)],
										f[o(y(-0x50e), 0x25cF700aABf)],
										f[o(y(-0X536), 0X195Aa0ad0F5d)],
										f[o(y(-0X51A), 0x38d6FC9452E)],
										f[o(y(-1344), 0xb832Ee45d7)],
										f[o(y(-1316), 31157435915477)],
										f[o(y(-1363), 20268436054439)],
										f[o(y(-1341), 0XfAD6478C5E5)],
										f[o(y(-0x4Fe), 0X194795a3B922)],
									};
								F = 6;
							end;
						end;
					end;
				end;
			else
				if F <= 8 then
					if F <= 6 then
						if F == 6 then
							V = f[o(y(-1328), 0X1bC0fC2f44bE)];
							F = 7;
						end;
					else
						if F <= 7 then
							if F == 7 then
								C = {};
								F = 0x8;
							end;
						else
							if F == 8 then
								P = 0;
								F = 9;
							end;
						end;
					end;
				else
					if F <= 0x9 then
						if F == 0x9 then
							for I = 1, 0X40, 0x1 do
								local y = V:byte(I);
								C[y] = I - 0x1;
								P = P + y;
							end;
							F = 0Xa;
						end;
					else
						if F <= 10 then
							if F == 0xA then
								n = {
										0X5,
										0X2,
										0x3,
										4,
									};
								F = 11;
							end;
						else
							if F == 0xB then
								return ((function(I, y, f, o, V, C, P, n, A, k, U, s, ...)
									local e;
									local F, K, i, b, z, t, p, j, l, S, E, B, d, D, x, v, R, g, a, r, II, Iy, If, Io, Ic, IV, IC, IP, In, IX, IZ, IA, Ik, IO, IU, Iu, IG, Is, Iw, Ie, Iq, IT, IF, IM, IK, IH, Ii, Ib, IQ, Iz, It, Ip, Ij, Il, IS, IE, Im, IB, Id, ID, IN, Ix, Ih, IW, IY, Iv, IR, Ig;
									local Ia, Ir;
									local IJ;
									local IL;
									local yI, yy;
									local yf, yo;
									local yc, yV;
									local yC;
									local yP;
									local yn;
									local yX;
									local yZ;
									local yA;
									local yk;
									local yO;
									local yU;
									local function yu(...)
										local I;
										local y = sY.unpack or io;
										local function f(...)
											return { n = W("#", ...), ... };
										end;
										local function o(y, ...)
											if y == 50739 then
												I = f({ [-15125997] = yf(p, ...), ... });
												return nil, ...;
											end;
										end;
										local c = 50739;
										while c do
											c = o(c, ...);
										end;
										if I then
											return y(I, 1, I.n);
										end;
									end;
									local yG;
									local ys;
									local yw;
									local ye;
									local yq;
									local yT;
									local yF;
									local yM;
									local function yK(I)
										local function y(y)
											if y == 88197 then
												yy(Iy .. yP(I), 0);
												return nil;
											end;
										end;
										local f = 88197;
										while f do
											f = y(f);
										end;
									end;
									local function yH()
										local I;
										local y;
										local f;
										local o = sY.unpack or io;
										local function c(...)
											return { n = W("#", ...), ... };
										end;
										local function V(I, y, o)
											if I > 29904 then
												if I > 61890 then
													if I < 88055 then
														if I == 80225 then
															y = yA and yA();
															return 14115, y, o;
														end;
													else
														if I == 95885 then
															if not o then
																o = { [S] = 0, [E] = 0 };
																yq[y] = o;
															end;
															return 16253, y, o;
														end;
													end;
												else
													if I == 43555 then
														o = yq[y];
														return 95885, y, o;
													end;
												end;
											else
												if I > 15184 then
													if I == 16253 then
														f = c(o);
														return nil, y, o;
													end;
												else
													if I == 14115 then
														if not y then
															f = c(ye);
															return nil, y, o;
														end;
														return 43555, y, o;
													end;
												end;
											end;
										end;
										local C = 80225;
										while C do
											C, I, y = V(C, I, y);
										end;
										if f then
											return o(f, 1, f.n);
										end;
									end;
									local function yi(I, y)
										local f;
										local o;
										local c = sY.unpack or io;
										local function V(...)
											return { n = W("#", ...), ... };
										end;
										local function C(f, c)
											if f < 46237.5 then
												if 24336.5 > f then
													if f == 22779 then
														if c < 1 then
															o = V(nil);
															return nil, c;
														end;
														return 66581, c;
													end;
												else
													if f == 25894 then
														c = (I[S] - y) + 1;
														return 22779, c;
													end;
												end;
											else
												if 80459 > f then
													if f == 66581 then
														o = V(I[c]);
														return nil, c;
													end;
												else
													if f == 94337 then
														if y == 0 then
															o = V(nil);
															return nil, c;
														end;
														return 25894, c;
													end;
												end;
											end;
										end;
										local P = 94337;
										while P do
											P, f = C(P, f);
										end;
										if o then
											return c(o, 1, o.n);
										end;
									end;
									local function yb(I, y)
										local f;
										local o;
										local c = sY.unpack or io;
										local function V(...)
											return { n = W("#", ...), ... };
										end;
										local function C(f, c)
											if 54351 > f then
												if 31236.5 > f then
													if f == 17348 then
														if Ia then
															o = V(Ia(y + 1));
															return nil, c;
														end;
														return nil, c;
													end;
												else
													if f == 45125 then
														if c then
															if not c[1] and (Ia and c[2]) then
																c[1] = Ia(c[2]);
															end;
															o = V(c[1]);
															return nil, c;
														end;
														return 17348, c;
													end;
												end;
											else
												if f > 71244.5 then
													if f == 78912 then
														c = yi(I, y);
														return 45125, c;
													end;
												else
													if f == 63577 then
														if y == 0 then
															o = V(yT);
															return nil, c;
														end;
														return 78912, c;
													end;
												end;
											end;
										end;
										local P = 63577;
										while P do
											P, f = C(P, f);
										end;
										if o then
											return c(o, 1, o.n);
										end;
									end;
									local function yQ(I, y, ...)
										local f;
										local function o(o, c)
											local V;
											local C;
											local P = sY.unpack or io;
											local function n(...)
												return { n = W("#", ...), ... };
											end;
											local function A(V, P)
												if V < 11674 then
													if V == 8870 then
														C = n(P);
														return nil, P;
													end;
												else
													if V > 36006 then
														if V == 57534 then
															P = y(o, c);
															return 14478, P;
														end;
													else
														if V == 14478 then
															if #I ~= f then
																yy(Io, 2);
															end;
															return 8870, P;
														end;
													end;
												end;
											end;
											local k = 57534;
											while k do
												k, V = A(k, V);
											end;
											if C then
												return P(C, 1, C.n);
											end;
										end;
										local c;
										local V = sY.unpack or io;
										local function C(...)
											return { n = W("#", ...), ... };
										end;
										local function P(V, ...)
											if V < 36068 then
												if V < 20456.5 then
													if V == 4921 then
														if bO(y) ~= If then
															c = C(yn(I, y, ...));
															return nil, ...;
														end;
														return 36144, ...;
													end;
												else
													if V == 35992 then
														if y == nil then
															c = C(yn(I, ...));
															return nil, ...;
														end;
														return 4921, ...;
													end;
												end;
											else
												if V < 47339.5 then
													if V == 36144 then
														f = #I;
														return 58535, ...;
													end;
												else
													if V == 58535 then
														c = C(yn(I, o, ...));
														return nil, ...;
													end;
												end;
											end;
										end;
										local n = 35992;
										while n do
											n = P(n, ...);
										end;
										if c then
											return V(c, 1, c.n);
										end;
									end;
									local function yz(I)
										local y;
										local f;
										local o;
										local c;
										local V;
										local C = sY.unpack or io;
										local function P(...)
											return { n = W("#", ...), ... };
										end;
										local function n(y, f, o, c, C)
											if y > 54688 then
												if y > 74712.5 then
													if y < 84535 then
														if y == 78959 then
															c = yi(f, 1);
															return 34577, f, o, c, C;
														end;
													else
														if y == 90111 then
															if C == 0 and (f[S] > 0 and o > f[S]) then
																V = P(yy(Ic, 2));
																return nil, f, o, c, C;
															end;
															return 70466, f, o, c, C;
														end;
													end;
												else
													if 66280 > y then
														if y == 62094 then
															f = yH();
															return 47282, f, o, c, C;
														end;
													else
														if y == 70466 then
															if C > 0 then
																if o <= C then
																	V = P(Ia(o + 1));
																	return nil, f, o, c, C;
																end;
																local I = yi(f, o - C);
																if I then
																	if not I[1] and (Ia and I[2]) then
																		I[1] = Ia(I[2]);
																	end;
																	V = P(I[1]);
																	return nil, f, o, c, C;
																end;
																V = P(Ia(o + 1));
																return nil, f, o, c, C;
															end;
															return 10508, f, o, c, C;
														end;
													end;
												end;
											else
												if 26940.5 > y then
													if y < 14906 then
														if y == 10508 then
															V = P(yb(f, o));
															return nil, f, o, c, C;
														end;
													else
														if y == 19304 then
															if bO(I) == If then
																if Ia then
																	V = P(Ia(I));
																	return nil, f, o, c, C;
																end;
																V = P(nil);
																return nil, f, o, c, C;
															end;
															return 62094, f, o, c, C;
														end;
													end;
												else
													if y > 40929.5 then
														if y == 47282 then
															o = yI(I) or 1;
															return 78959, f, o, c, C;
														end;
													else
														if y == 34577 then
															C = c and c[5] or 0;
															return 90111, f, o, c, C;
														end;
													end;
												end;
											end;
										end;
										local A = 19304;
										while A do
											A, y, f, o, c = n(A, y, f, o, c);
										end;
										if V then
											return C(V, 1, V.n);
										end;
									end;
									local function yt(I, y)
										local f;
										local o;
										local c = sY.unpack or io;
										local function V(...)
											return { n = W("#", ...), ... };
										end;
										local function C(f, c)
											if f < 47463.5 then
												if 24948 > f then
													if f == 21976 then
														if Ir then
															Ir(I, y);
														end;
														return 60061, c;
													end;
												else
													if f > 31393 then
														if f == 34866 then
															o = V(I);
															return nil, c;
														end;
													else
														if f == 27920 then
															if bO(I) == IV then
																local f = yi(c, 1);
																local C = f and f[5] or 0;
																if C > 0 then
																	if I <= C then
																		o = V(Ir(I + 1, y));
																		return nil, c;
																	end;
																	I = I - C;
																end;
																if I == 0 then
																	yT = y;
																	o = V();
																	return nil, c;
																end;
																local P = yi(c, I);
																if P then
																	P[1] = y;
																	if Ir and P[2] then
																		Ir(P[2], y);
																	end;
																	o = V(P[2]);
																	return nil, c;
																end;
																if Ir then
																	o = V(Ir(I + 1, y));
																	return nil, c;
																end;
																yy(IC, 2);
															end;
															return 79808, c;
														end;
													end;
												end;
											else
												if f > 69934.5 then
													if f > 82693.5 then
														if f == 85579 then
															c = yH();
															return 27920, c;
														end;
													else
														if f == 79808 then
															if ys[I] then
																yy(IP, 2);
															end;
															return 21976, c;
														end;
													end;
												else
													if f == 60061 then
														for f = 1, c[S], 1 do
															if c[f][2] == I then
																c[f][1] = y;
															end;
														end;
														return 34866, c;
													end;
												end;
											end;
										end;
										local P = 85579;
										while P do
											P, f = C(P, f);
										end;
										if o then
											return c(o, 1, o.n);
										end;
									end;
									local function yp(I, y)
										local f, o;
										local c;
										local V = sY.unpack or io;
										local function C(...)
											return { n = W("#", ...), ... };
										end;
										local function P(f, o, V)
											if 28442.5 > f then
												if f == 25416 then
													o, V = yZ(I, y);
													return 34758, o, V;
												end;
											else
												if f > 33113.5 then
													if f == 34758 then
														if o and Ir then
															Ir(o, yT);
														end;
														return 31469, o, V;
													end;
												else
													if f == 31469 then
														c = C(o, V);
														return nil, o, V;
													end;
												end;
											end;
										end;
										local n = 25416;
										while n do
											n, f, o = P(n, f, o);
										end;
										if c then
											return V(c, 1, c.n);
										end;
									end;
									local function yj(I, y)
										local f;
										local o;
										local c;
										local V;
										local C;
										local P;
										local n = sY.unpack or io;
										local function A(...)
											return { n = W("#", ...), ... };
										end;
										local function k(f, o, c, V, C, n)
											if f < 57128 then
												if f > 10864 then
													if f > 18798 then
														if f > 30575.5 then
															if f == 38266 then
																P = A(yy(I, C));
																return nil, o, c, V, C, n;
															end;
														else
															if f == 22885 then
																C = yI(y) or 1;
																return 14711, o, c, V, C, n;
															end;
														end;
													else
														if f == 14711 then
															if C == 0 then
																P = A(yy(I, 0));
																return nil, o, c, V, C, n;
															end;
															return 77747, o, c, V, C, n;
														end;
													end;
												else
													if 4492 > f then
														if f == 1967 then
															n = yi(o, C);
															return 95154, o, c, V, C, n;
														end;
													else
														if f == 7017 then
															c = yi(o, 1);
															return 79982, o, c, V, C, n;
														end;
													end;
												end;
											else
												if 78864.5 > f then
													if 76868.5 > f then
														if f == 75990 then
															if bO(I) ~= x then
																P = A(yy(I, y));
																return nil, o, c, V, C, n;
															end;
															return 98320, o, c, V, C, n;
														end;
													else
														if f == 77747 then
															if V > 0 then
																P = A(yy(I, C));
																return nil, o, c, V, C, n;
															end;
															return 1967, o, c, V, C, n;
														end;
													end;
												else
													if 87568 > f then
														if f == 79982 then
															V = c and c[5] or 0;
															return 22885, o, c, V, C, n;
														end;
													else
														if f < 96737 then
															if f == 95154 then
																if n then
																	local y = n[4] or (n[3] and n[3][9653459]) or 0;
																	P = A(yy(((yF or In)) .. (g .. (y .. (IX .. I))), 0));
																	return nil, o, c, V, C, n;
																end;
																return 38266, o, c, V, C, n;
															end;
														else
															if f == 98320 then
																o = yH();
																return 7017, o, c, V, C, n;
															end;
														end;
													end;
												end;
											end;
										end;
										local U = 75990;
										while U do
											U, f, o, c, V, C = k(U, f, o, c, V, C);
										end;
										if P then
											return n(P, 1, P.n);
										end;
									end;
									local function yl(...)
										local I;
										local y;
										local f;
										local o;
										local c;
										local V;
										local C;
										local P = sY.unpack or io;
										local function n(...)
											return { n = W("#", ...), ... };
										end;
										local function A(I, y, f, o, c, V, P, ...)
											if 53912.5 > I then
												if 21950.5 > I then
													if I > 13136 then
														if I == 18412 then
															y = yf(p, ...);
															return 7860, y, f, o, c, V, P, ...;
														end;
													else
														if I == 7860 then
															if y == 0 then
																C = n(yy(IZ, 2));
																return nil, y, f, o, c, V, P, ...;
															end;
															return 36651, y, f, o, c, V, P, ...;
														end;
													end;
												else
													if 31070 > I then
														if I == 25489 then
															o = yH();
															return 49868, y, f, o, c, V, P, ...;
														end;
													else
														if 43259.5 > I then
															if I == 36651 then
																f = ...;
																return 70503, y, f, o, c, V, P, ...;
															end;
														else
															if I == 49868 then
																c = yi(o, 1);
																return 74962, y, f, o, c, V, P, ...;
															end;
														end;
													end;
												end;
											else
												if I > 65805 then
													if I > 72732.5 then
														if I < 81972.5 then
															if I == 74962 then
																V = c and c[4] or 0;
																return 57957, y, f, o, c, V, P, ...;
															end;
														else
															if I == 88983 then
																C = n(yy(P, 0));
																return nil, y, f, o, c, V, P, ...;
															end;
														end;
													else
														if I == 70503 then
															if f then
																C = n(...);
																return nil, y, f, o, c, V, P, ...;
															end;
															return 25489, y, f, o, c, V, P, ...;
														end;
													end;
												else
													if I > 59532 then
														if I == 61107 then
															if bO(P) == x then
																C = n(yy(((yF or In)) .. (g .. (V .. (IX .. P))), 0));
																return nil, y, f, o, c, V, P, ...;
															end;
															return 88983, y, f, o, c, V, P, ...;
														end;
													else
														if I == 57957 then
															P = y > 1 and yf(2, ...) or IA;
															return 61107, y, f, o, c, V, P, ...;
														end;
													end;
												end;
											end;
										end;
										local k = 18412;
										while k do
											k, I, y, f, o, c, V = A(k, I, y, f, o, c, V, ...);
										end;
										if C then
											return P(C, 1, C.n);
										end;
									end;
									local function yS(I, ...)
										local y;
										local f;
										local o;
										local c;
										local V;
										local C = sY.unpack or io;
										local function P(...)
											return { n = W("#", ...), ... };
										end;
										local function n(y, f, o, c, C, ...)
											if y > 52775.5 then
												if 64814 > y then
													if y == 64715 then
														if not C[1] then
															for I = o + 1, f[S], 1 do
																f[I] = nil;
															end;
															f[S] = o;
															f[E] = c;
														end;
														return 19419, f, o, c, C, ...;
													end;
												else
													if 69073 > y then
														if y == 64913 then
															f = yH();
															return 11364, f, o, c, C, ...;
														end;
													else
														if y == 73233 then
															c = f[E];
															return 40836, f, o, c, C, ...;
														end;
													end;
												end;
											else
												if 15391.5 > y then
													if y == 11364 then
														o = f[S];
														return 73233, f, o, c, C, ...;
													end;
												else
													if y > 30127.5 then
														if y == 40836 then
															C = yu(yc(I, ...));
															return 64715, f, o, c, C, ...;
														end;
													else
														if y == 19419 then
															V = P(IJ(C, 1, C[-15125997]));
															return nil, f, o, c, C, ...;
														end;
													end;
												end;
											end;
										end;
										local A = 64913;
										while A do
											A, y, f, o, c = n(A, y, f, o, c, ...);
										end;
										if V then
											return C(V, 1, V.n);
										end;
									end;
									local function yE(I, y, ...)
										local f;
										local o;
										local c;
										local V;
										local C;
										local P = sY.unpack or io;
										local function n(...)
											return { n = W("#", ...), ... };
										end;
										local function A(f, o, c, V, P, ...)
											if 36405 > f then
												if f < 16731.5 then
													if f == 1299 then
														if not P[1] then
															for I = c + 1, o[S], 1 do
																o[I] = nil;
															end;
															o[S] = c;
															o[E] = V;
														end;
														return 32534, o, c, V, P, ...;
													end;
												else
													if f > 32349 then
														if f == 32534 then
															C = n(IJ(P, 1, P[-15125997]));
															return nil, o, c, V, P, ...;
														end;
													else
														if f == 32164 then
															c = o[S];
															return 95538, o, c, V, P, ...;
														end;
													end;
												end;
											else
												if f < 59198.5 then
													if f == 40276 then
														P = yu(yV(I, y, ...));
														return 1299, o, c, V, P, ...;
													end;
												else
													if f < 86829.5 then
														if f == 78121 then
															o = yH();
															return 32164, o, c, V, P, ...;
														end;
													else
														if f == 95538 then
															V = o[E];
															return 40276, o, c, V, P, ...;
														end;
													end;
												end;
											end;
										end;
										local k = 78121;
										while k do
											k, f, o, c, V = A(k, f, o, c, V, ...);
										end;
										if C then
											return P(C, 1, C.n);
										end;
									end;
									local function ym(I)
										local y;
										local f;
										local o = sY.unpack or io;
										local function c(...)
											return { n = W("#", ...), ... };
										end;
										local function V(y, o)
											if y > 18095.5 then
												if y < 53689.5 then
													if y == 28820 then
														if bO(I) ~= x then
															f = c();
															return nil, o;
														end;
														return 78559, o;
													end;
												else
													if y == 78559 then
														o = {};
														return 7371, o;
													end;
												end;
											else
												if y == 7371 then
													for y = 1, #I, 1 do
														local f = I:sub(y, y);
														if not u[Ik](IO, f, 1, true) then
															yy(IU, 2);
														end;
														if o[f] then
															yy(Iu, 2);
														end;
														o[f] = true;
													end;
													return nil, o;
												end;
											end;
										end;
										local C = 28820;
										while C do
											C, y = V(C, y);
										end;
										if f then
											return o(f, 1, f.n);
										end;
									end;
									local function yB(I, y, f)
										local o;
										local c;
										local V;
										local C;
										local P;
										local n;
										local A;
										local k;
										local U = sY.unpack or io;
										local function s(...)
											return { n = W("#", ...), ... };
										end;
										local function e(o, c, V, C, P, n, A, U)
											if o < 55510 then
												if 32660.5 > o then
													if o > 5978.5 then
														if 20497 > o then
															if o == 9881 then
																if c:find(Ie) then
																	U = U + 1;
																end;
																return 58956, c, V, C, P, n, A, U;
															end;
														else
															if o == 31113 then
																n = C and C[3];
																return 37504, c, V, C, P, n, A, U;
															end;
														end;
													else
														if o == 2076 then
															if bO(I) == IG then
																local o = yq[I];
																if not o or o[S] == 0 then
																	k = s(yO(I, y, f));
																	return nil, c, V, C, P, n, A, U;
																end;
																local e = yI(y) or 0;
																local F;
																if e == 0 then
																	F = o[o[S]];
																else
																	F = o[(o[S] - e) + 1];
																end;
																local K = f;
																if bO(K) ~= x then
																	k = s(yO(I, y, f));
																	return nil, c, V, C, P, n, A, U;
																end;
																ym(K);
																if not F then
																	if bO(K) ~= x then
																		k = s(nil);
																		return nil, c, V, C, P, n, A, U;
																	end;
																	local I = {};
																	k = s(IJ(I, 1, #K));
																	return nil, c, V, C, P, n, A, U;
																end;
																local i = F[3];
																local b = {};
																for I = 1, #K, 1 do
																	local y = K:sub(I, I);
																	if y == S then
																		b[I] = i and i[11953363] or R;
																	elseif y == B then
																		b[I] = yF;
																	elseif y == Is then
																		b[I] = F[4] or (i and i[9653459]) or -1;
																	elseif y == Iw then
																		b[I] = F[2];
																	elseif y == Ie then
																		b[I] = i and #((i[14467841] or {})) or 0;
																		b[I + 1] = i and i[2740438] or false;
																	else
																		b[I] = nil;
																	end;
																end;
																local z = #K;
																if K:find(Ie) then
																	z = z + 1;
																end;
																k = s(IJ(b, 1, z));
																return nil, c, V, C, P, n, A, U;
															end;
															return 59578, c, V, C, P, n, A, U;
														end;
													end;
												else
													if o < 41277 then
														if 35856 > o then
															if o == 34208 then
																V = yH();
																return 94677, c, V, C, P, n, A, U;
															end;
														else
															if o == 37504 then
																A = {};
																return 92620, c, V, C, P, n, A, U;
															end;
														end;
													else
														if 48823 > o then
															if o == 45050 then
																if bO(c) ~= x then
																	k = s(yO(I, c));
																	return nil, c, V, C, P, n, A, U;
																end;
																return 31113, c, V, C, P, n, A, U;
															end;
														else
															if o == 52596 then
																ym(c);
																return 34208, c, V, C, P, n, A, U;
															end;
														end;
													end;
												end;
											else
												if 70689 > o then
													if o > 58690 then
														if o > 59267 then
															if o == 59578 then
																c = y;
																return 81800, c, V, C, P, n, A, U;
															end;
														else
															if o == 58956 then
																k = s(IJ(A, 1, U));
																return nil, c, V, C, P, n, A, U;
															end;
														end;
													else
														if o == 58424 then
															U = #c;
															return 9881, c, V, C, P, n, A, U;
														end;
													end;
												else
													if 91731 > o then
														if o > 86321 then
															if o == 90842 then
																if bO(I) == IV then
																	if I == 0 then
																		if bO(c) ~= x then
																			k = s(yO(I, c));
																			return nil, c, V, C, P, n, A, U;
																		end;
																		local y = {};
																		for I = 1, #c, 1 do
																			local f = c:sub(I, I);
																			if f == S then
																				y[I] = z;
																			elseif f == B then
																				y[I] = IT;
																			elseif f == Is then
																				y[I] = -1;
																			elseif f == Iw then
																				y[I] = yB;
																			elseif f == Ie then
																				y[I] = 0;
																			else
																				y[I] = nil;
																			end;
																		end;
																		k = s(IJ(y, 1, #c));
																		return nil, c, V, C, P, n, A, U;
																	end;
																	C = yi(V, I);
																	if not C then
																		if V[S] > 0 and bO(c) == x then
																			local I = {};
																			local y = #c;
																			if c:find(Ie) then
																				y = y + 1;
																			end;
																			k = s(IJ(I, 1, y));
																			return nil, c, V, C, P, n, A, U;
																		end;
																		k = s(yO(I + 1, c));
																		return nil, c, V, C, P, n, A, U;
																	end;
																	P = C[2];
																else
																	if not yG[I] then
																		k = s(yO(I, c));
																		return nil, c, V, C, P, n, A, U;
																	end;
																	P = I;
																	C = { [2] = I, [3] = yG[I] };
																end;
																return 45050, c, V, C, P, n, A, U;
															end;
														else
															if o == 81800 then
																if bO(I) == IV and I < 0 then
																	yy(Iq, 2);
																end;
																return 52596, c, V, C, P, n, A, U;
															end;
														end;
													else
														if 93648.5 > o then
															if o == 92620 then
																for I = 1, #c, 1 do
																	local y = c:sub(I, I);
																	if y == S then
																		A[I] = n and n[11953363] or R;
																	elseif y == B then
																		A[I] = yF;
																	elseif y == Is then
																		A[I] = (C and C[4]) or (n and n[9653459]) or -1;
																	elseif y == Iw then
																		A[I] = P;
																	elseif y == Ie then
																		A[I] = n and #((n[14467841] or {})) or 0;
																		A[I + 1] = n and n[2740438] or false;
																	else
																		A[I] = nil;
																	end;
																end;
																return 58424, c, V, C, P, n, A, U;
															end;
														else
															if o == 94677 then
																if bO(I) == IV then
																	local y = yi(V, 1);
																	local f = y and y[5] or 0;
																	if f > 0 then
																		if I <= f then
																			k = s(yO(I + 1, c));
																			return nil, c, V, C, P, n, A, U;
																		end;
																		I = I - f;
																	end;
																end;
																return 90842, c, V, C, P, n, A, U;
															end;
														end;
													end;
												end;
											end;
										end;
										local F = 2076;
										while F do
											F, o, c, V, C, P, n, A = e(F, o, c, V, C, P, n, A);
										end;
										if k then
											return U(k, 1, k.n);
										end;
									end;
									local function yd(...)
										local I;
										local y;
										local f, o, c;
										local V;
										local C;
										local P;
										local n = sY.unpack or io;
										local function A(...)
											return { n = W("#", ...), ... };
										end;
										local function k(I, y, f, o, c, V, C, n, ...)
											if I < 47508.5 then
												if 20035 > I then
													if I < 3066.5 then
														if I == 2290 then
															if bO(f) == IG then
																o = yq[f] or { [S] = 0 };
																V = y[2];
																c = yI(y[3]) or 0;
															else
																o = yH();
																V = f;
																c = yI(y[2]) or 1;
															end;
															return 43080, y, f, o, c, V, C, n, ...;
														end;
													else
														if I == 3843 then
															for I = n, 1, -1 do
																local y = o[I];
																if y then
																	local I = y[3];
																	local f = I and I[11953363] or R;
																	local o = y[4] or (I and I[9653459]) or 0;
																	local c = ((yF or In)) .. (g .. o);
																	if f ~= R then
																		c = c .. (IF .. f);
																	end;
																	C[#C + 1] = c;
																end;
															end;
															return 85350, y, f, o, c, V, C, n, ...;
														end;
													end;
												else
													if I < 39653.5 then
														if I == 36227 then
															n = o[S] - c;
															return 98663, y, f, o, c, V, C, n, ...;
														end;
													else
														if I == 43080 then
															C = {};
															return 64088, y, f, o, c, V, C, n, ...;
														end;
													end;
												end;
											else
												if I < 67353.5 then
													if I > 58012.5 then
														if I == 64088 then
															if V ~= nil then
																C[#C + 1] = yP(V);
															end;
															return 36227, y, f, o, c, V, C, n, ...;
														end;
													else
														if I == 51937 then
															y = yu(...);
															return 70619, y, f, o, c, V, C, n, ...;
														end;
													end;
												else
													if I < 77984.5 then
														if I == 70619 then
															f = y[1];
															return 2290, y, f, o, c, V, C, n, ...;
														end;
													else
														if 92006.5 > I then
															if I == 85350 then
																P = A(sY[IM](C, IK) .. IK);
																return nil, y, f, o, c, V, C, n, ...;
															end;
														else
															if I == 98663 then
																if V ~= nil or bO(y[1]) ~= IG then
																	n = n + 1;
																end;
																return 3843, y, f, o, c, V, C, n, ...;
															end;
														end;
													end;
												end;
											end;
										end;
										local U = 51937;
										while U do
											U, I, y, f, o, c, V, C = k(U, I, y, f, o, c, V, C, ...);
										end;
										if P then
											return n(P, 1, P.n);
										end;
									end;
									local yD;
									local yN;
									local function yx(I, y, f, o, c, V, C)
										local P, n;
										local A;
										local k, U, s, e, F, i, b, z, t;
										local p;
										local j = 1;
										while true do
											if j <= 2 then
												if j <= 1 then
													if j == 1 then
														P, n = I[3898373], I[10670481];
														j = 2;
													end;
												else
													if j == 2 then
														A = 1;
														j = 3;
													end;
												end;
											else
												if j <= 3 then
													if j == 3 then
														p = f[4];
														j = 4;
													end;
												else
													if j == 4 then
														while true do
															k = P[A];
															A = A + 1;
															U = k[1];
															local j = k[4875535];
															if j and j ~= p then
																p = j;
																f[4] = j;
																yM[D] = j;
															end;
															s = k[5];
															if U < 0 then
																U = -U;
																z = U % 65;
																b = ((U - z)) / 65;
																U = z;
																if b ~= p then
																	p = b;
																	f[4] = b;
																	yM[D] = b;
																end;
															end;
															if U <= 39 then
																if U <= 6 then
																	if U <= 5 then
																		if U <= 2 then
																			if U <= 1 then
																				if U == 1 then
																					e = k[2];
																					f[1] = nil;
																					f[2] = nil;
																					f[3] = nil;
																					V[S] = C;
																					return o[s], o[e];
																				else
																					yK(U);
																				end;
																			else
																				if U == 2 then
																					e = k[2];
																					F = k[3];
																					o[s] = o[e] ^ o[F];
																				else
																					yK(U);
																				end;
																			end;
																		else
																			if U <= 3 then
																				if U == 3 then
																					e = k[2];
																					F = k[3];
																					o[s] = o[e] + o[F];
																				else
																					yK(U);
																				end;
																			else
																				if U <= 4 then
																					if U == 4 then
																						e = k[2];
																						o[s] = not o[e];
																					else
																						yK(U);
																					end;
																				else
																					if U == 5 then
																						e = k[2];
																						F = k[3];
																						o[s] = o[e] > o[F];
																					else
																						yK(U);
																					end;
																				end;
																			end;
																		end;
																	else
																		if U == 6 then
																			e = k[2];
																			o[s] = n[e];
																		else
																			yK(U);
																		end;
																	end;
																else
																	if U <= 25 then
																		if U <= 21 then
																			if U <= 12 then
																				if U <= 11 then
																					if U <= 8 then
																						if U <= 7 then
																							if U == 7 then
																								o[s] = yD[K];
																							else
																								yK(U);
																							end;
																						else
																							if U == 8 then
																								e = k[2];
																								F = k[3];
																								o[s] = o[e] .. o[F];
																							else
																								yK(U);
																							end;
																						end;
																					else
																						if U <= 9 then
																							if U == 9 then
																								e = k[2];
																								F = k[3];
																								b = yI(o[s]);
																								if b == nil then
																									yy(Im .. (bO(o[s]) .. IB), 0);
																								end;
																								o[s] = b;
																								b = yI(o[e]);
																								if b == nil then
																									yy(Id .. (bO(o[e]) .. IB), 0);
																								end;
																								o[e] = b;
																								b = yI(o[F]);
																								if b == nil then
																									yy(ID .. (bO(o[F]) .. IB), 0);
																								end;
																								o[F] = b;
																							else
																								yK(U);
																							end;
																						else
																							if U <= 10 then
																								if U == 10 then
																									e = k[2];
																									F = k[3];
																									o[s] = o[e] - o[F];
																								else
																									yK(U);
																								end;
																							else
																								if U == 11 then
																									o[s] = nil;
																								else
																									yK(U);
																								end;
																							end;
																						end;
																					end;
																				else
																					if U == 12 then
																						e = k[2];
																						o[s] = o[e];
																					else
																						yK(U);
																					end;
																				end;
																			else
																				if U <= 16 then
																					if U <= 13 then
																						if U == 13 then
																							e = k[2];
																							F = k[3];
																							i = k[4];
																							b = o[e];
																							if s ~= 0 then
																								o[s] = nil;
																							end;
																							if Ia and (b == Ia and ((o[F[1]] == nil or o[F[1]] == 1))) then
																								if not f[1] then
																									f[1] = Ia(f[2]);
																								end;
																								if i == -1 then
																									o[s] = { [-15125997] = 1, f[1] };
																								elseif i == 2 then
																									o[s], o[s + 1] = f[1], nil;
																								elseif i == 1 then
																									o[s] = f[1];
																								end;
																							else
																								local I = yG[b];
																								local y = I == nil and not ys[b];
																								if y then
																									f[5] = ((f[5] or 0)) + 1;
																								end;
																								if i == -1 then
																									o[s] = yu(b(o[F[1]], o[F[2]]));
																								elseif i == 2 then
																									o[s], o[s + 1] = b(o[F[1]], o[F[2]]);
																								elseif i == 1 then
																									o[s] = b(o[F[1]], o[F[2]]);
																								else
																									b(o[F[1]], o[F[2]]);
																								end;
																								if y then
																									f[5] = f[5] - 1;
																								end;
																							end;
																						else
																							yK(U);
																						end;
																					else
																						if U <= 14 then
																							if U == 14 then
																								e = k[2];
																								F = k[3];
																								i = k[4];
																								if o[i] ~= o[i] then
																									o[s] = false;
																								elseif o[i] > 0 then
																									o[s] = o[e] <= o[F];
																								else
																									o[s] = o[e] >= o[F];
																								end;
																							else
																								yK(U);
																							end;
																						else
																							if U <= 15 then
																								if U == 15 then
																									f[1] = nil;
																									f[2] = nil;
																									f[3] = nil;
																									V[S] = C;
																									return;
																								else
																									yK(U);
																								end;
																							else
																								if U == 16 then
																									e = k[2];
																									if Ia and not f[1] then
																										f[1] = Ia(f[2]);
																									end;
																									b = f[1][n[e]];
																									if b == Ia then
																										b = yD[IH];
																									elseif b == Ir then
																										b = yD[Ii];
																									elseif b == yZ then
																										b = yD[Ib];
																									elseif b == yX then
																										b = yD[Iz];
																									elseif b == yc then
																										b = yD[Ij];
																									elseif b == yV then
																										b = yD[Il];
																									elseif b == yy then
																										b = yD[IS];
																									elseif b == yC then
																										b = yD[IE];
																									end;
																									o[s] = b;
																								else
																									yK(U);
																								end;
																							end;
																						end;
																					end;
																				else
																					if U <= 19 then
																						if U <= 18 then
																							if U <= 17 then
																								if U == 17 then
																									e = k[2];
																									F = k[3];
																									o[s] = o[e][F];
																								else
																									yK(U);
																								end;
																							else
																								if U == 18 then
																									e = k[2];
																									F = k[3];
																									o[s] = o[e] == o[F];
																								else
																									yK(U);
																								end;
																							end;
																						else
																							if U == 19 then
																								e = k[2];
																								F = k[3];
																								if bO(F) == IN then
																									for I = 1, #F, 1 do
																										o[s][(e + I) - 1] = o[F[I]];
																									end;
																								else
																									b = o[F];
																									for I = 1, b[-15125997], 1 do
																										o[s][(e + I) - 1] = b[I];
																									end;
																								end;
																							else
																								yK(U);
																							end;
																						end;
																					else
																						if U <= 20 then
																							if U == 20 then
																								e = k[2];
																								y[s][1] = o[e];
																							else
																								yK(U);
																							end;
																						else
																							if U == 21 then
																								e = k[2];
																								i = k[4];
																								b = o[e];
																								if s ~= 0 then
																									o[s] = nil;
																								end;
																								if Ia and b == Ia then
																									if not f[1] then
																										f[1] = Ia(f[2]);
																									end;
																									if i == -1 then
																										o[s] = { [-15125997] = 1, f[1] };
																									elseif i == 2 then
																										o[s], o[s + 1] = f[1], nil;
																									elseif i == 1 then
																										o[s] = f[1];
																									end;
																								else
																									local I = yG[b];
																									local y = I == nil and not ys[b];
																									if y then
																										f[5] = ((f[5] or 0)) + 1;
																									end;
																									if i == -1 then
																										o[s] = yu(b());
																									elseif i == 2 then
																										o[s], o[s + 1] = b();
																									elseif i == 1 then
																										o[s] = b();
																									else
																										b();
																									end;
																									if y then
																										f[5] = f[5] - 1;
																									end;
																								end;
																							else
																								yK(U);
																							end;
																						end;
																					end;
																				end;
																			end;
																		else
																			if U <= 22 then
																				if U == 22 then
																					e = k[2];
																					F = k[3];
																					i = k[4];
																					b = o[e];
																					if s ~= 0 then
																						o[s] = nil;
																					end;
																					if Ia and (b == Ia and ((o[F[1]] == nil or o[F[1]] == 1))) then
																						if not f[1] then
																							f[1] = Ia(f[2]);
																						end;
																						if i == -1 then
																							o[s] = { [-15125997] = 1, f[1] };
																						elseif i == 2 then
																							o[s], o[s + 1] = f[1], nil;
																						elseif i == 1 then
																							o[s] = f[1];
																						end;
																					else
																						local I = yG[b];
																						local y = I == nil and not ys[b];
																						if y then
																							f[5] = ((f[5] or 0)) + 1;
																						end;
																						if i == -1 then
																							o[s] = yu(b(o[F[1]]));
																						elseif i == 2 then
																							o[s], o[s + 1] = b(o[F[1]]);
																						elseif i == 1 then
																							o[s] = b(o[F[1]]);
																						else
																							b(o[F[1]]);
																						end;
																						if y then
																							f[5] = f[5] - 1;
																						end;
																					end;
																				else
																					yK(U);
																				end;
																			else
																				if U <= 24 then
																					if U <= 23 then
																						if U == 23 then
																							e = k[2];
																							if Ia and not f[1] then
																								f[1] = Ia(f[2]);
																							end;
																							f[1][n[s]] = o[e];
																						else
																							yK(U);
																						end;
																					else
																						if U == 24 then
																							e = k[2];
																							F = k[3];
																							o[s] = o[e] * o[F];
																						else
																							yK(U);
																						end;
																					end;
																				else
																					if U == 25 then
																						o[s] = nil;
																						o[s] = {};
																					else
																						yK(U);
																					end;
																				end;
																			end;
																		end;
																	else
																		if U <= 38 then
																			if U <= 26 then
																				if U == 26 then
																					e = k[2];
																					F = k[3];
																					o[s][o[e]] = o[F];
																				else
																					yK(U);
																				end;
																			else
																				if U <= 31 then
																					if U <= 29 then
																						if U <= 28 then
																							if U <= 27 then
																								if U == 27 then
																									e = k[2];
																									o[s] = -o[e];
																								else
																									yK(U);
																								end;
																							else
																								if U == 28 then
																									e = k[2];
																									F = k[3];
																									o[s] = o[e] <= o[F];
																								else
																									yK(U);
																								end;
																							end;
																						else
																							if U == 29 then
																								e = k[2];
																								b = ((I[14504425] or {}))[e];
																								local c = b[14136061];
																								z = {};
																								if c then
																									for I = 1, #c, 1 do
																										local f = c[I];
																										if f < 0 then
																											z[I] = y[-f];
																										else
																											z[I] = o[f];
																										end;
																									end;
																								end;
																								if Ia and not f[1] then
																									f[1] = Ia(f[2]);
																								end;
																								o[s] = yN(b, z, f[1]);
																							else
																								yK(U);
																							end;
																						end;
																					else
																						if U <= 30 then
																							if U == 30 then
																								b = o[s];
																								if Ia and b == Ia then
																									if not f[1] then
																										f[1] = Ia(f[2]);
																									end;
																									local I = f[1];
																									f[1] = nil;
																									f[2] = nil;
																									f[3] = nil;
																									V[S] = C;
																									return I;
																								end;
																								if b == f[2] then
																									local y, f = yw(I);
																									o, c = y, f;
																									A = 1;
																								else
																									if yG[b] == nil and not ys[b] then
																										f[5] = ((f[5] or 0)) + 1;
																									end;
																									local I = yu(b());
																									f[1] = nil;
																									f[2] = nil;
																									f[3] = nil;
																									V[S] = C;
																									return IJ(I, 1, I[-15125997]);
																								end;
																							else
																								yK(U);
																							end;
																						else
																							if U == 31 then
																								o[s] = nil;
																							else
																								yK(U);
																							end;
																						end;
																					end;
																				else
																					if U <= 34 then
																						if U <= 32 then
																							if U == 32 then
																								e = k[2];
																								b = o[e];
																								o[s] = nil;
																								o[s] = { b };
																							else
																								yK(U);
																							end;
																						else
																							if U <= 33 then
																								if U == 33 then
																									e = k[2];
																									o[s] = o[e][1];
																								else
																									yK(U);
																								end;
																							else
																								if U == 34 then
																									e = k[2];
																									F = k[3];
																									i = k[4];
																									o[s] = o[e] + o[F];
																									o[s] = o[s] - o[i];
																								else
																									yK(U);
																								end;
																							end;
																						end;
																					else
																						if U <= 36 then
																							if U <= 35 then
																								if U == 35 then
																									A = s;
																								else
																									yK(U);
																								end;
																							else
																								if U == 36 then
																									b = o[s];
																									z = bO(b);
																									if z == IV or z == x or z == Ix then
																										yy(Ih .. (z .. IW), 2);
																									end;
																								else
																									yK(U);
																								end;
																							end;
																						else
																							if U <= 37 then
																								if U == 37 then
																									e = k[2];
																									b = o[s];
																									o[s] = nil;
																									if b then
																										A = e;
																									end;
																								else
																									yK(U);
																								end;
																							else
																								if U == 38 then
																									e = k[2];
																									F = k[3];
																									o[s] = nil;
																								else
																									yK(U);
																								end;
																							end;
																						end;
																					end;
																				end;
																			end;
																		else
																			if U == 39 then
																				e = k[2];
																				F = k[3];
																				i = k[4];
																				if F == 0 then
																					b = o[s] + 1;
																					o[s] = b;
																					if b <= o[e] then
																						A = i;
																					end;
																				else
																					b = o[s] + o[F];
																					o[s] = b;
																					if b ~= b then
 
																					elseif o[F] ~= o[F] then
 
																					elseif o[F] > 0 then
																						if b <= o[e] then
																							A = i;
																						end;
																					else
																						if b >= o[e] then
																							A = i;
																						end;
																					end;
																				end;
																			else
																				yK(U);
																			end;
																		end;
																	end;
																end;
															else
																if U <= 55 then
																	if U <= 53 then
																		if U <= 44 then
																			if U <= 43 then
																				if U <= 41 then
																					if U <= 40 then
																						if U == 40 then
																							e = k[2];
																							F = k[3];
																							b = { [-15125997] = 0 };
																							for I, y in yo(e) do
																								b[-15125997] = b[-15125997] + 1;
																								b[b[-15125997]] = o[y];
																							end;
																							if F ~= 0 then
																								z = o[F];
																								for I = 1, z[-15125997], 1 do
																									b[-15125997] = b[-15125997] + 1;
																									b[b[-15125997]] = z[I];
																								end;
																							end;
																							o[s] = b;
																						else
																							yK(U);
																						end;
																					else
																						if U == 41 then
																							e = k[2];
																							b = o[s];
																							o[s] = nil;
																							if not b then
																								A = e;
																							end;
																						else
																							yK(U);
																						end;
																					end;
																				else
																					if U <= 42 then
																						if U == 42 then
																							e = k[2];
																							if Ia and not f[1] then
																								f[1] = Ia(f[2]);
																							end;
																							o[s] = nil;
																							o[s] = f[1][n[e]];
																						else
																							yK(U);
																						end;
																					else
																						if U == 43 then
																							e = k[2];
																							b, z = o[s], o[e];
																							if Ia and (b == Ia and ((z[-15125997] == 0 or z[1] == nil or z[1] == 1))) then
																								if not f[1] then
																									f[1] = Ia(f[2]);
																								end;
																								local I = f[1];
																								f[1] = nil;
																								f[2] = nil;
																								f[3] = nil;
																								V[S] = C;
																								return I;
																							end;
																							if b == f[2] then
																								local y, f = yw(I, IJ(z, 1, z[-15125997]));
																								o, c = y, f;
																								A = 1;
																							else
																								if yG[b] == nil and not ys[b] then
																									f[5] = ((f[5] or 0)) + 1;
																								end;
																								local I = yu(b(IJ(z, 1, z[-15125997])));
																								f[1] = nil;
																								f[2] = nil;
																								f[3] = nil;
																								V[S] = C;
																								return IJ(I, 1, I[-15125997]);
																							end;
																						else
																							yK(U);
																						end;
																					end;
																				end;
																			else
																				if U == 44 then
																					e = k[2];
																					o[s] = #o[e];
																				else
																					yK(U);
																				end;
																			end;
																		else
																			if U <= 48 then
																				if U <= 45 then
																					if U == 45 then
																						f[1] = nil;
																						f[2] = nil;
																						f[3] = nil;
																						V[S] = C;
																						return o[s];
																					else
																						yK(U);
																					end;
																				else
																					if U <= 46 then
																						if U == 46 then
																							e = k[2];
																							F = k[3];
																							o[s] = o[e] ~= o[F];
																						else
																							yK(U);
																						end;
																					else
																						if U <= 47 then
																							if U == 47 then
																								e = k[2];
																								F = k[3];
																								f[1] = nil;
																								f[2] = nil;
																								f[3] = nil;
																								V[S] = C;
																								return o[s], o[e], o[F];
																							else
																								yK(U);
																							end;
																						else
																							if U == 48 then
																								e = k[2];
																								F = k[3];
																								o[s] = o[e] < o[F];
																							else
																								yK(U);
																							end;
																						end;
																					end;
																				end;
																			else
																				if U <= 52 then
																					if U <= 50 then
																						if U <= 49 then
																							if U == 49 then
																								e = k[2];
																								F = k[3];
																								o[s] = o[e] / o[F];
																							else
																								yK(U);
																							end;
																						else
																							if U == 50 then
																								e = k[2];
																								F = k[3];
																								i = k[4];
																								b = o[s];
																								z = o[e];
																								t = o[F];
																								local I, y;
																								if IL and b == IL then
																									I, y = IL(z, t);
																								elseif Ia and (b == Ia and ((z == nil or z == 1))) then
																									if not f[1] then
																										f[1] = Ia(f[2]);
																									end;
																									I, y = f[1], nil;
																								else
																									local o = yG[b];
																									local c = o == nil and not ys[b];
																									local C;
																									if o ~= nil then
																										C = V[E] or 0;
																										V[E] = C + 2;
																										if V[E] > 1000000 then
																											yy(IY, 2);
																										end;
																									end;
																									if c then
																										f[5] = ((f[5] or 0)) + 1;
																									end;
																									I, y = b(z, t);
																									if c then
																										f[5] = f[5] - 1;
																									end;
																									if C then
																										V[E] = C;
																									end;
																								end;
																								if I == nil then
																									A = i[1];
																								else
																									o[F] = I;
																									b = i[2];
																									if b < 0 then
																										o[-b] = { I };
																									else
																										o[b] = I;
																									end;
																									b = i[3];
																									if b < 0 then
																										o[-b] = { y };
																									else
																										o[b] = y;
																									end;
																									if i[4] ~= 0 then
																										A = i[4];
																									end;
																								end;
																							else
																								yK(U);
																							end;
																						end;
																					else
																						if U <= 51 then
																							if U == 51 then
																								e = k[2];
																								F = k[3];
																								i = k[4];
																								b = o[e];
																								if s ~= 0 then
																									o[s] = nil;
																								end;
																								if Ia and (b == Ia and ((o[F[1]] == nil or o[F[1]] == 1))) then
																									if not f[1] then
																										f[1] = Ia(f[2]);
																									end;
																									if i == -1 then
																										o[s] = { [-15125997] = 1, f[1] };
																									elseif i == 2 then
																										o[s], o[s + 1] = f[1], nil;
																									elseif i == 1 then
																										o[s] = f[1];
																									end;
																								else
																									local I = yG[b];
																									local y = I == nil and not ys[b];
																									if y then
																										f[5] = ((f[5] or 0)) + 1;
																									end;
																									if i == -1 then
																										o[s] = yu(b(o[F[1]], o[F[2]], o[F[3]]));
																									elseif i == 2 then
																										o[s], o[s + 1] = b(o[F[1]], o[F[2]], o[F[3]]);
																									elseif i == 1 then
																										o[s] = b(o[F[1]], o[F[2]], o[F[3]]);
																									else
																										b(o[F[1]], o[F[2]], o[F[3]]);
																									end;
																									if y then
																										f[5] = f[5] - 1;
																									end;
																								end;
																							else
																								yK(U);
																							end;
																						else
																							if U == 52 then
																								e = k[2];
																								F = k[3];
																								o[s] = o[e] % o[F];
																							else
																								yK(U);
																							end;
																						end;
																					end;
																				else
																					if U == 53 then
																						e = k[2];
																						o[s] = y[e][1];
																					else
																						yK(U);
																					end;
																				end;
																			end;
																		end;
																	else
																		if U <= 54 then
																			if U == 54 then
																				for I = 1, #s, 1 do
																					o[s[I]] = nil;
																				end;
																			else
																				yK(U);
																			end;
																		else
																			if U == 55 then
																				e = k[2];
																				b = o[s];
																				if Ia and (b == Ia and ((o[e[1]] == nil or o[e[1]] == 1))) then
																					if not f[1] then
																						f[1] = Ia(f[2]);
																					end;
																					local I = f[1];
																					f[1] = nil;
																					f[2] = nil;
																					f[3] = nil;
																					V[S] = C;
																					return I;
																				end;
																				if b == f[2] then
																					local y, f = yw(I, o[e[1]], o[e[2]]);
																					o, c = y, f;
																					A = 1;
																				else
																					if yG[b] == nil and not ys[b] then
																						f[5] = ((f[5] or 0)) + 1;
																					end;
																					local I = yu(b(o[e[1]], o[e[2]]));
																					f[1] = nil;
																					f[2] = nil;
																					f[3] = nil;
																					V[S] = C;
																					return IJ(I, 1, I[-15125997]);
																				end;
																			else
																				yK(U);
																			end;
																		end;
																	end;
																else
																	if U <= 56 then
																		if U == 56 then
																			e = k[2];
																			F = k[3];
																			if s ~= e and s ~= F then
																				o[s] = nil;
																			end;
																			o[s] = o[e][o[F]];
																		else
																			yK(U);
																		end;
																	else
																		if U <= 59 then
																			if U <= 58 then
																				if U <= 57 then
																					if U == 57 then
																						b = o[s];
																						f[1] = nil;
																						f[2] = nil;
																						f[3] = nil;
																						V[S] = C;
																						return IJ(b, 1, b[-15125997]);
																					else
																						yK(U);
																					end;
																				else
																					if U == 58 then
																						e = k[2];
																						b = o[s];
																						if Ia and (b == Ia and ((o[e[1]] == nil or o[e[1]] == 1))) then
																							if not f[1] then
																								f[1] = Ia(f[2]);
																							end;
																							local I = f[1];
																							f[1] = nil;
																							f[2] = nil;
																							f[3] = nil;
																							V[S] = C;
																							return I;
																						end;
																						if b == f[2] then
																							local y, f = yw(I, o[e[1]]);
																							o, c = y, f;
																							A = 1;
																						else
																							if yG[b] == nil and not ys[b] then
																								f[5] = ((f[5] or 0)) + 1;
																							end;
																							local I = yu(b(o[e[1]]));
																							f[1] = nil;
																							f[2] = nil;
																							f[3] = nil;
																							V[S] = C;
																							return IJ(I, 1, I[-15125997]);
																						end;
																					else
																						yK(U);
																					end;
																				end;
																			else
																				if U == 59 then
																					e = k[2];
																					F = k[3];
																					b = o[s];
																					if b == nil then
																						z = o[e];
																						t = o[F];
																						if bO(z) == IN or bO(z) == x or bO(z) == Iv then
																							yy(IR .. (t .. (Ig .. bO(z))), 2);
																						end;
																					end;
																				else
																					yK(U);
																				end;
																			end;
																		else
																			if U <= 60 then
																				if U == 60 then
																					e = k[2];
																					F = k[3];
																					i = k[4];
																					b, z = o[e], o[F];
																					if s ~= 0 then
																						o[s] = nil;
																					end;
																					if Ia and (b == Ia and ((z[-15125997] == 0 or z[1] == nil or z[1] == 1))) then
																						if not f[1] then
																							f[1] = Ia(f[2]);
																						end;
																						if i == -1 then
																							o[s] = { [-15125997] = 1, f[1] };
																						elseif i == 1 then
																							o[s] = f[1];
																						end;
																					else
																						local I = yG[b] == nil and not ys[b];
																						local y, c;
																						if yG[b] ~= nil then
																							y = V[E] or 0;
																							c = z[-15125997];
																							V[E] = y + c;
																							if V[E] > 1000000 then
																								yy(IY, 2);
																							end;
																						end;
																						if I then
																							f[5] = ((f[5] or 0)) + 1;
																						end;
																						if i == -1 then
																							o[s] = yu(b(IJ(z, 1, z[-15125997])));
																						elseif i == 1 then
																							o[s] = b(IJ(z, 1, z[-15125997]));
																						else
																							b(IJ(z, 1, z[-15125997]));
																						end;
																						if I then
																							f[5] = f[5] - 1;
																						end;
																						if y then
																							V[E] = y;
																						end;
																					end;
																				else
																					yK(U);
																				end;
																			else
																				if U <= 62 then
																					if U <= 61 then
																						if U == 61 then
																							e = k[2];
																							b = o[s];
																							if Ia and (b == Ia and ((o[e[1]] == nil or o[e[1]] == 1))) then
																								if not f[1] then
																									f[1] = Ia(f[2]);
																								end;
																								local I = f[1];
																								f[1] = nil;
																								f[2] = nil;
																								f[3] = nil;
																								V[S] = C;
																								return I;
																							end;
																							if b == f[2] then
																								local y, f = yw(I, o[e[1]], o[e[2]], o[e[3]]);
																								o, c = y, f;
																								A = 1;
																							else
																								if yG[b] == nil and not ys[b] then
																									f[5] = ((f[5] or 0)) + 1;
																								end;
																								local I = yu(b(o[e[1]], o[e[2]], o[e[3]]));
																								f[1] = nil;
																								f[2] = nil;
																								f[3] = nil;
																								V[S] = C;
																								return IJ(I, 1, I[-15125997]);
																							end;
																						else
																							yK(U);
																						end;
																					else
																						if U == 62 then
																							e = k[2];
																							F = k[3];
																							o[s] = o[e] >= o[F];
																						else
																							yK(U);
																						end;
																					end;
																				else
																					if U <= 63 then
																						if U == 63 then
																							e = k[2];
																							o[s][1] = o[e];
																						else
																							yK(U);
																						end;
																					else
																						if U == 64 then
																							o[s] = c;
																						else
																							yK(U);
																						end;
																					end;
																				end;
																			end;
																		end;
																	end;
																end;
															end;
														end;
														j = 0;
													end;
												end;
											end;
											if j == 0 then
												break;
											end;
										end;
									end;
									local yh;
									local yW;
									local yY = 1;
									while true do
										if yY <= 22 then
											if yY <= 11 then
												if yY <= 5 then
													if yY <= 2 then
														if yY <= 1 then
															if yY == 1 then
																e = c;
																yY = 2;
															end;
														else
															if yY == 2 then
																F, K, i, b, z, t, p, j, l, S, E, B, d, D, x, v, R, g, a, r, II, Iy, If, Io, Ic, IV, IC, IP, In, IX, IZ, IA, Ik, IO, IU, Iu, IG, Is, Iw, Ie, Iq, IT, IF, IM, IK, IH, Ii, Ib, IQ, Iz, It, Ip, Ij, Il, IS, IE, Im, IB, Id, ID, IN, Ix, Ih, IW, IY, Iv, IR, Ig = e[1], e[2], e[3], e[4], e[5], e[6], e[7], e[8], e[9], e[10], e[11], e[12], e[13], e[14], e[15], e[16], e[17], e[18], e[19], e[20], e[21], e[22], e[23], e[24], e[25], e[26], e[27], e[28], e[29], e[30], e[31], e[32], e[33], e[34], e[35], e[36], e[37], e[38], e[39], e[40], e[41], e[42], e[43], e[44], e[45], e[46], e[47], e[48], e[49], e[50], e[51], e[52], e[53], e[54], e[55], e[56], e[57], e[58], e[59], e[60], e[61], e[62], e[63], e[64], e[65], e[66], e[67], e[68];
																yY = 3;
															end;
														end;
													else
														if yY <= 3 then
															if yY == 3 then
																Ia, Ir = y, o;
																yY = 4;
															end;
														else
															if yY <= 4 then
																if yY == 4 then
																	IJ = V or sY[F];
																	yY = 5;
																end;
															else
																if yY == 5 then
																	IL = L;
																	yY = 6;
																end;
															end;
														end;
													end;
												else
													if yY <= 8 then
														if yY <= 6 then
															if yY == 6 then
																yI, yy = s, C;
																yY = 7;
															end;
														else
															if yY <= 7 then
																if yY == 7 then
																	yf, yo = A, N;
																	yY = 8;
																end;
															else
																if yY == 8 then
																	yc, yV = X, Rc;
																	yY = 9;
																end;
															end;
														end;
													else
														if yY <= 9 then
															if yY == 9 then
																yC = Q;
																yY = 10;
															end;
														else
															if yY <= 10 then
																if yY == 10 then
																	yP = tq;
																	yY = 11;
																end;
															else
																if yY == 11 then
																	yn = sY and sY[K];
																	yY = 12;
																end;
															end;
														end;
													end;
												end;
											else
												if yY <= 16 then
													if yY <= 13 then
														if yY <= 12 then
															if yY == 12 then
																yX = M;
																yY = 13;
															end;
														else
															if yY == 13 then
																yZ = O or Y;
																yY = 14;
															end;
														end;
													else
														if yY <= 14 then
															if yY == 14 then
																yA = m and m[i];
																yY = 15;
															end;
														else
															if yY <= 15 then
																if yY == 15 then
																	yk = sY[b];
																	yY = 16;
																end;
															else
																if yY == 16 then
																	yO = yX and yX[z];
																	yY = 17;
																end;
															end;
														end;
													end;
												else
													if yY <= 19 then
														if yY <= 17 then
															if yY == 17 then
																yU = yX and yX[t];
																yY = 18;
															end;
														else
															if yY <= 18 then
																if yY == 18 then
																	yG = n({}, { [j] = l });
																	yY = 19;
																end;
															else
																if yY == 19 then
																	ys = {};
																	yY = 20;
																end;
															end;
														end;
													else
														if yY <= 20 then
															if yY == 20 then
																ye = { [S] = 0, [E] = 0 };
																yY = 21;
															end;
														else
															if yY <= 21 then
																if yY == 21 then
																	yq = n({}, { [j] = l });
																	yY = 22;
																end;
															else
																if yY == 22 then
																	yT = Ia and Ia(1) or f or h;
																	yY = 23;
																end;
															end;
														end;
													end;
												end;
											end;
										else
											if yY <= 33 then
												if yY <= 27 then
													if yY <= 24 then
														if yY <= 23 then
															if yY == 23 then
																yF = (yO and yO(1, B)) or d;
																yY = 24;
															end;
														else
															if yY == 24 then
																__Prometheus0x5b_line_state = { [D] = 1 };
																yY = 25;
															end;
														end;
													else
														if yY <= 25 then
															if yY == 25 then
																yM = __Prometheus0x5b_line_state;
																yY = 26;
															end;
														else
															if yY <= 26 then
																if yY == 26 then
																	__Prometheus0x5b_map_error = function(I)
																			local y;
																			local f;
																			local o = sY.unpack or io;
																			local function c(...)
																				return { n = W("#", ...), ... };
																			end;
																			local function V(y, o)
																				if 40488 > y then
																					if y > 18171.5 then
																						if y == 21476 then
																							if o == I then
																								f = c(I);
																								return nil, o;
																							end;
																							return 59500, o;
																						end;
																					else
																						if y == 14867 then
																							o = I:gsub(v, R, 1);
																							return 21476, o;
																						end;
																					end;
																				else
																					if y < 60982.5 then
																						if y == 59500 then
																							f = c(yF .. (g .. (yM[D] .. (a .. (tq(yM[r]) .. (II .. o))))));
																							return nil, o;
																						end;
																					else
																						if y == 62465 then
																							if bO(I) ~= x then
																								f = c(I);
																								return nil, o;
																							end;
																							return 14867, o;
																						end;
																					end;
																				end;
																			end;
																			local C = 62465;
																			while C do
																				C, y = V(C, y);
																			end;
																			if f then
																				return o(f, 1, f.n);
																			end;
																		end;
																	yY = 27;
																end;
															else
																if yY == 27 then
																	yD = {
																			[IH] = yz,
																			[Ii] = yt,
																			[Ib] = yp,
																			[IQ] = yp,
																			[Iz] = n({ [z] = yB, [t] = yd, [It] = yB }, { [Ip] = yX }),
																			[Ij] = yS,
																			[Il] = yE,
																			[IS] = yj,
																			[IE] = yl,
																			[K] = yQ,
																		};
																	yY = 28;
																end;
															end;
														end;
													end;
												else
													if yY <= 30 then
														if yY <= 28 then
															if yY == 28 then
																ys[yD[IH]] = true;
																yY = 29;
															end;
														else
															if yY <= 29 then
																if yY == 29 then
																	ys[yD[Ii]] = true;
																	yY = 30;
																end;
															else
																if yY == 30 then
																	ys[yD[Ib]] = true;
																	yY = 31;
																end;
															end;
														end;
													else
														if yY <= 31 then
															if yY == 31 then
																ys[yD[IQ]] = true;
																yY = 32;
															end;
														else
															if yY <= 32 then
																if yY == 32 then
																	ys[yD[Ij]] = true;
																	yY = 33;
																end;
															else
																if yY == 33 then
																	ys[yD[Il]] = true;
																	yY = 34;
																end;
															end;
														end;
													end;
												end;
											else
												if yY <= 39 then
													if yY <= 36 then
														if yY <= 34 then
															if yY == 34 then
																ys[yD[IS]] = true;
																yY = 35;
															end;
														else
															if yY <= 35 then
																if yY == 35 then
																	ys[yD[IE]] = true;
																	yY = 36;
																end;
															else
																if yY == 36 then
																	ys[yD[K]] = true;
																	yY = 37;
																end;
															end;
														end;
													else
														if yY <= 37 then
															if yY == 37 then
																ys[yD[Iz]] = true;
																yY = 38;
															end;
														else
															if yY <= 38 then
																if yY == 38 then
																	ys[yD[Iz][z]] = true;
																	yY = 39;
																end;
															else
																if yY == 39 then
																	ys[yD[Iz][t]] = true;
																	yY = 40;
																end;
															end;
														end;
													end;
												else
													if yY <= 42 then
														if yY <= 40 then
															if yY == 40 then
																ys[yD[Iz][It]] = true;
																yY = 41;
															end;
														else
															if yY <= 41 then
																if yY == 41 then
																	yw = function(I, ...)
																			local y;
																			local f;
																			local o;
																			local c;
																			local V;
																			local C = sY.unpack or io;
																			local function P(...)
																				return { n = W("#", ...), ... };
																			end;
																			local function n(y, f, o, c, C, ...)
																				if y > 60822.5 then
																					if y > 67541.5 then
																						if y == 69437 then
																							o = f and #f or 0;
																							return 65646, f, o, c, C, ...;
																						end;
																					else
																						if y == 65646 then
																							if not I[2740438] and o <= 3 then
																								c = yk and yk(I[14437437] or 0) or {};
																								if o == 0 then
																									V = P(c);
																									return nil, f, o, c, C, ...;
																								end;
																								local y, n, A = ...;
																								local k = f[1];
																								if k < 0 then
																									c[-k] = { y };
																								else
																									c[k] = y;
																								end;
																								if o >= 2 then
																									local I = f[2];
																									if I < 0 then
																										c[-I] = { n };
																									else
																										c[I] = n;
																									end;
																								end;
																								if o == 3 then
																									local I = f[3];
																									if I < 0 then
																										c[-I] = { A };
																									else
																										c[I] = A;
																									end;
																								end;
																							else
																								local y = yu(...);
																								c = yk and yk(I[14437437] or 0) or {};
																								for I = 1, o, 1 do
																									local o = f[I];
																									local V = y[I];
																									if o < 0 then
																										c[-o] = { V };
																									else
																										c[o] = V;
																									end;
																								end;
																								C = { [-15125997] = 0 };
																								if I[2740438] then
																									local I = o + 1;
																									if y[-15125997] > o then
																										C[-15125997] = y[-15125997] - o;
																									end;
																									for f = 1, C[-15125997], 1 do
																										C[f] = y[(I + f) - 1];
																									end;
																								end;
																								y = nil;
																							end;
																							return 55999, f, o, c, C, ...;
																						end;
																					end;
																				else
																					if y < 34384 then
																						if y == 12769 then
																							f = I[14467841];
																							return 69437, f, o, c, C, ...;
																						end;
																					else
																						if y == 55999 then
																							V = P(c, C);
																							return nil, f, o, c, C, ...;
																						end;
																					end;
																				end;
																			end;
																			local A = 12769;
																			while A do
																				A, y, f, o, c = n(A, y, f, o, c, ...);
																			end;
																			if V then
																				return C(V, 1, V.n);
																			end;
																		end;
																	yY = 42;
																end;
															else
																if yY == 42 then
																	yN = function(I, y, f)
																			local o;
																			local c;
																			local V = sY.unpack or io;
																			local function C(...)
																				return { n = W("#", ...), ... };
																			end;
																			local function P(V)
																				if V > 64116.5 then
																					if V < 91375.5 then
																						if V == 87679 then
																							c = C(o);
																							return nil;
																						end;
																					else
																						if V == 95072 then
																							yG[o] = I;
																							return 87679;
																						end;
																					end;
																				else
																					if V == 40554 then
																						if Ia and Ir then
																							o = function(...)
																									local f;
																									local c;
																									local V;
																									local C, P;
																									local n;
																									local A = sY.unpack or io;
																									local function k(...)
																										return { n = W("#", ...), ... };
																									end;
																									local function U(f, c, V, C, P, A, ...)
																										if f < 42571.5 then
																											if 33255 > f then
																												if 14750 > f then
																													if f == 8737 then
																														C[5] = nil;
																														return 43966, c, V, C, P, A, ...;
																													end;
																												else
																													if f > 26204 then
																														if f == 31645 then
																															C[3] = I;
																															return 81528, c, V, C, P, A, ...;
																														end;
																													else
																														if f == 20763 then
																															C[1] = false;
																															return 41177, c, V, C, P, A, ...;
																														end;
																													end;
																												end;
																											else
																												if f < 36390 then
																													if f == 34865 then
																														C = c[V + 1];
																														return 37915, c, V, C, P, A, ...;
																													end;
																												else
																													if f < 39546 then
																														if f == 37915 then
																															if not C then
																																C = {};
																																c[V + 1] = C;
																															end;
																															return 20763, c, V, C, P, A, ...;
																														end;
																													else
																														if f == 41177 then
																															C[2] = o;
																															return 31645, c, V, C, P, A, ...;
																														end;
																													end;
																												end;
																											end;
																										else
																											if f < 73755.5 then
																												if f < 47194.5 then
																													if f == 43966 then
																														c[S] = V + 1;
																														return 65983, c, V, C, P, A, ...;
																													end;
																												else
																													if f < 58203 then
																														if f == 50423 then
																															V = c[S];
																															return 34865, c, V, C, P, A, ...;
																														end;
																													else
																														if f == 65983 then
																															P, A = yw(I, ...);
																															return 87290, c, V, C, P, A, ...;
																														end;
																													end;
																												end;
																											else
																												if f < 84409 then
																													if f == 81528 then
																														C[4] = nil;
																														return 8737, c, V, C, P, A, ...;
																													end;
																												else
																													if 90877 > f then
																														if f == 87290 then
																															n = k(yx(I, y, C, P, A, c, V));
																															return nil, c, V, C, P, A, ...;
																														end;
																													else
																														if f == 94464 then
																															c = yH();
																															return 50423, c, V, C, P, A, ...;
																														end;
																													end;
																												end;
																											end;
																										end;
																									end;
																									local s = 94464;
																									while s do
																										s, f, c, V, C, P = U(s, f, c, V, C, P, ...);
																									end;
																									if n then
																										return A(n, 1, n.n);
																									end;
																								end;
																							if f ~= yT then
																								Ir(o, f);
																							end;
																						else
																							o = function(...)
																									local c;
																									local V;
																									local C;
																									local P, n;
																									local A;
																									local k = sY.unpack or io;
																									local function U(...)
																										return { n = W("#", ...), ... };
																									end;
																									local function s(c, V, C, P, n, k, ...)
																										if 32101.5 > c then
																											if c > 12302.5 then
																												if c < 18660 then
																													if c == 18361 then
																														P[5] = nil;
																														return 6244, V, C, P, n, k, ...;
																													end;
																												else
																													if 25346.5 > c then
																														if c == 18959 then
																															P = V[C + 1];
																															return 3210, V, C, P, n, k, ...;
																														end;
																													else
																														if c == 31734 then
																															A = U(yx(I, y, P, n, k, V, C));
																															return nil, V, C, P, n, k, ...;
																														end;
																													end;
																												end;
																											else
																												if 4007 > c then
																													if c == 3210 then
																														if not P then
																															P = {};
																															V[C + 1] = P;
																														end;
																														return 90502, V, C, P, n, k, ...;
																													end;
																												else
																													if c < 5524 then
																														if c == 4804 then
																															P[4] = nil;
																															return 18361, V, C, P, n, k, ...;
																														end;
																													else
																														if c == 6244 then
																															V[S] = C + 1;
																															return 51311, V, C, P, n, k, ...;
																														end;
																													end;
																												end;
																											end;
																										else
																											if c < 78481.5 then
																												if c < 41890 then
																													if c == 32469 then
																														V = yH();
																														return 95598, V, C, P, n, k, ...;
																													end;
																												else
																													if 61487.5 > c then
																														if c == 51311 then
																															n, k = yw(I, ...);
																															return 31734, V, C, P, n, k, ...;
																														end;
																													else
																														if c == 71664 then
																															P[2] = o;
																															return 85299, V, C, P, n, k, ...;
																														end;
																													end;
																												end;
																											else
																												if c > 87900.5 then
																													if 93050 > c then
																														if c == 90502 then
																															P[1] = f;
																															return 71664, V, C, P, n, k, ...;
																														end;
																													else
																														if c == 95598 then
																															C = V[S];
																															return 18959, V, C, P, n, k, ...;
																														end;
																													end;
																												else
																													if c == 85299 then
																														P[3] = I;
																														return 4804, V, C, P, n, k, ...;
																													end;
																												end;
																											end;
																										end;
																									end;
																									local e = 32469;
																									while e do
																										e, c, V, C, P, n = s(e, c, V, C, P, n, ...);
																									end;
																									if A then
																										return k(A, 1, A.n);
																									end;
																								end;
																						end;
																						return 95072;
																					end;
																				end;
																			end;
																			local n = 40554;
																			while n do
																				n = P(n);
																			end;
																			if c then
																				return V(c, 1, c.n);
																			end;
																		end;
																	yY = 43;
																end;
															end;
														end;
													else
														if yY <= 43 then
															if yY == 43 then
																yh = Ia and Ia(1) or f or h;
																yY = 44;
															end;
														else
															if yY <= 44 then
																if yY == 44 then
																	yW = yN(I[1], {}, yh);
																	yY = 45;
																end;
															else
																if yY == 45 then
																	return yW(...);
																end;
															end;
														end;
													end;
												end;
											end;
										end;
										if yY == 0 then
											break;
										end;
									end;
								end))(e({
									{
										{ 0xe, 3, 0X1 },
										{ 41, 1, 13 },
										{
											5,
											0x8,
											61,
											1,
										},
										{ 0x1F, 1, 0Xf },
										{ 81, 0X1, 4 },
										{ 16, 82, 0x1D },
										{ 70, 0x3, 0 },
										{ 0x50, 0x1, 12 },
										{ 22, 7, 0X1 },
										{ 0X39, 0xdc4C3d, 5 },
										{ 0X34, 0X14, -1 },
										{
											0x1f,
											4,
											0x6,
											1,
										},
										{
											55,
											0X1,
											40,
											1,
										},
										{ 0x10, 0X19, 15 },
										{
											86,
											6,
											3,
											1,
										},
										{ 0x34, 21, f[o(y(-0X4F4), 13866342575015)] },
										{ 0X45, 0X2, 0x4 },
										{ 0X30, 3, 2 },
										{
											0x39,
											0x853ed2,
											23,
											0X1,
										},
										{ 26, 9653459, 0X2 },
										{
											5,
											9,
											80,
											0x1,
										},
										{ 0x3c, 2, 7 },
										{ 58, 0X1, 0X6 },
										{
											51,
											8,
											44,
											1,
										},
										{ 74, 4, 0X8 },
										{ 0X34, 16, f[o(y(-0X525), 4639764546252)] },
										{ 0X42, 0X2, 0X9 },
										{ 73, 0X1, 1 },
										{
											0x1A,
											0x853ed2,
											0X32,
											1,
										},
										{
											0X4C,
											0X2,
											0X12,
											1,
										},
										{ 65, 1, 5 },
										{ 0X3f, 5, 1 },
										{
											0x32,
											6,
											79,
											0x1,
										},
										{ 0X3c, 0x1, 1 },
										{ 74, 0X1, 7 },
										{ 0x13, 0x1, 11 },
										{ 16, 0X7, 0xb },
										{
											0X17,
											4,
											0X20,
											0X1,
										},
										{ 0X11, 0X1, 0X9 },
										{ 0x2E, 2, 5 },
										{ 0x34, 6, f[o(y(-0x54f), 9006371018927)] },
										{
											86,
											4,
											0x24,
											1,
										},
										{ 0X16, 5, 0x1 },
										{ 88, 0x1, 10 },
										{ 31, 2, 0x5 },
										{ 0x46, 2, 0X1 },
										{
											18,
											0x853ed2,
											31,
											1,
										},
										{ 18, 2740438, true },
										{ 16, 75, 27 },
										{ 18, 3898373, f[o(y(-1338), 0X1FC4563a4427)] },
										{
											0x5,
											0x1,
											0x3e,
											0x1,
										},
										{ 0X10, 0Xb, 0Xc },
										{ 83, 3898373, f[o(y(-1299), 0x43cA68b6574)] },
										{ 52, 11, 0x4 },
										{ 0X10, 0x63, 30 },
										{ 0x2E, 0x5, 0X10 },
										{ 0X1, 3, 0X1 },
										{ 11, 3, 4 },
										{ 0x3f, 1, 1 },
										{
											88,
											3,
											14,
											1,
										},
										{ 53, 5, 0X11 },
										{ 0x10, 26, 19 },
										{ 0x10, 1, 1 },
										{ 0X23, 0x6, 4 },
										{ 0x2A, 0X4, 0 },
										{ 52, 4, f[o(y(-0X528), 23783711227092)] },
										{ 0X49, 0X3, 0x1 },
										{
											0X53,
											10670481,
											52,
											1,
										},
										{ 52, 5, f[o(y(-0x54A), 27261966951979)] },
										{ 2, 0x6, 35 },
										{ 11, 0x4, 5 },
										{ 86, 1, 0X2 },
										{ 16, 0X5, 0xa },
										{
											0X1d,
											0x1,
											0x49,
											1,
										},
										{ 0X3d, 0X1, 5 },
										{ 50, 0X2, 0x4 },
										{ 28, 0X1, 0XA },
										{ 0X55, 2, 0Xc },
										{ 14, 0X7, 0X1 },
										{ 72, 0x1, 10 },
										{ 0X47, 1, 0X5 },
										{ 15, 1, 1 },
										{ 52, 0x17, f[o(y(-0X510), 18417930092663)] },
										{ 0X50, 2, 5 },
										{ 42, 0x2, 1 },
										{ 0X52, 1, 7 },
									},
									{
										{ 0X16, 1, 65 },
										{
											5,
											0xb,
											0x38,
											1,
										},
										{ 0X23, 7, 1 },
										{ 0x34, 0x3, 0X5 },
										{ 66, 1, 8 },
										{
											0x1A,
											0XA2D191,
											0x2d,
											1,
										},
										{
											0X4C,
											1,
											26,
											1,
										},
										{
											0X56,
											5,
											42,
											1,
										},
										{ 0X1, 0X4, 21 },
										{ 60, 3, 1 },
										{
											40,
											0XA2d191,
											0x22,
											0x1,
										},
										{ 0X2B, 4, 0X5 },
										{
											26,
											0XdCc301,
											8,
											1,
										},
										{ 0X34, 0Xa, 3 },
										{ 25, 1, 7 },
										{ 35, 1, 65 },
										{ 0x53, 9653459, 0X1 },
										{ 16, 15, 0Xd },
										{ 59, 0x3, 0x5 },
										{ 0x2E, 0X3, 16 },
										{ 0X34, 0x7, f[o(y(-1321), 0x1541e4D76D66)] },
										{ 7, 0x1, 0x1 },
										{ 0x27, 1, 0Xd },
										{ 0X1E, 0X1, f[o(y(-0x511), 0X49A801768b7)] },
										{ 53, 1, 16 },
										{ 0x17, 2, 3 },
										{ 74, 0x3, 0x8 },
										{
											0x4C,
											0X3,
											0X39,
											0x1,
										},
										{ 0X10, 43, 23 },
										{ 33, 1, 1 },
										{ 42, 3, 0 },
										{ 36, 3, 0 },
										{ 0x21, 0x2, 1 },
										{
											0X5,
											5,
											0x42,
											1,
										},
										{
											5,
											0Xc,
											17,
											1,
										},
										{ 47, 0X2, 12 },
										{
											0x5,
											0X14,
											21,
											1,
										},
										{ 66, 5, 0XC },
										{
											31,
											0X7,
											0X35,
											1,
										},
										{ 0x34, 17, f[o(y(-1314), 0xa08bB4E94Be)] },
										{ 59, 0X1, 0x2 },
										{
											0X14,
											1,
											15,
											0X1,
										},
										{ 0xF, 2, 0X7 },
										{ 0x46, 0x1, 0 },
										{ 0X21, 0x4, 0 },
										{ 0x58, 2, 3 },
										{ 0x3F, 0x2, 0x7 },
										{
											40,
											8732370,
											0x58,
											1,
										},
										{
											5,
											14,
											41,
											1,
										},
										{ 0X42, 0x4, 11 },
										{
											49,
											1,
											0xC,
											1,
										},
										{
											40,
											14136061,
											78,
											1,
										},
										{ 0x19, 0x3, 0X1 },
										{ 0x3f, 4, 0x5 },
										{
											0x26,
											1,
											0x1,
											1,
										},
										{ 0X16, 0x6, 0x1 },
										{ 86, 0x2, 0X2 },
										{ 2, 2, 5 },
										{ 43, 0x2, 0X5 },
										{ 0xE, 0x6, 1 },
										{ 40, 3898373, f[o(y(-0x4f5), 0X1a888A7E8aD2)] },
										{ 0X1, 0X2, 0X7 },
										{ 43, 3, 0X10 },
										{ 28, 0X2, 15 },
										{ 0x34, 0x13, f[o(y(-0X527), 30423332218440)] },
										{ 0X3B, 4, 0 },
										{ 11, 0X8, 0x6 },
										{ 39, 2, 6 },
										{ 0X22, 0X1, 1 },
										{ 0X2a, 1, 1 },
										{
											31,
											0x3,
											0x2e,
											0x1,
										},
										{ 82, 0X2, 5 },
										{ 46, 7, 9 },
										{ 0x10, 0x2f, 0x18 },
										{ 0X10, 52, 25 },
										{ 62, 0X1, 3 },
										{
											5,
											0xD,
											19,
											0X1,
										},
										{
											0x53,
											14504425,
											76,
											1,
										},
										{
											55,
											0x2,
											84,
											1,
										},
										{
											31,
											5,
											74,
											0X1,
										},
										{ 0x6, 0X4, 5 },
										{ 0X1, 1, 0X1 },
										{ 0X30, 1, 0x1 },
										{ 43, 6, 0X2 },
										{ 2, 1, 65 },
									},
									{
										{
											0x39,
											10670481,
											0x1E,
											1,
										},
										{
											0x5,
											0x2,
											64,
											0X1,
										},
										{ 0X49, 0x2, 7 },
										{ 0x3b, 0X2, 0x1 },
										{ 16, 81, 0X1C },
										{ 57, 0x3b7C05, f[o(y(-0x4F6), 29160404476488)] },
										{ 0x6, 3, 0 },
										{ 52, 0xf, f[o(y(-0x539), 0Xa3350ac67a6)] },
										{
											51,
											0X3,
											0X2,
											1,
										},
										{ 36, 4, 0 },
										{ 0X12, 0X934cD3, 15 },
										{ 0x3c, 0X5, 0X2 },
										{ 0X45, 0X3, 1 },
										{
											0x5,
											0x13,
											0X1C,
											1,
										},
										{ 6, 2, 1 },
										{
											0x58,
											8,
											20,
											1,
										},
										{
											0X1A,
											14504425,
											55,
											1,
										},
										{ 48, 2, 0x7 },
										{ 52, 0X18, f[o(y(-1350), 0X221d0e33C55)] },
										{
											5,
											16,
											85,
											1,
										},
										{ 77, 1, 5 },
										{
											89,
											0x1,
											0x3F,
											0X1,
										},
										{ 0X8, 0x1, 1 },
										{ 23, 1, 0x7 },
										{
											51,
											7,
											0X10,
											1,
										},
										{
											0x58,
											0X6,
											0x4b,
											1,
										},
										{ 43, 0x7, 1 },
										{ 0x36, 3, 15 },
										{ 0X34, 13, 0 },
										{ 0x34, 9, 0X2 },
										{
											84,
											14136061,
											4,
											0x1,
										},
										{ 0X34, 18, f[o(y(-0x533), 7804181481907)] },
										{ 83, 0x29D0d6, true },
										{ 24, 3, 4 },
										{ 69, 4, 0 },
										{
											0x5,
											4,
											67,
											1,
										},
										{
											0x58,
											0X7,
											0X47,
											0X1,
										},
										{ 0X18, 0x1, 0X5 },
										{
											0x17,
											5,
											0x18,
											0X1,
										},
										{ 46, 0X6, 0x9 },
										{
											86,
											0x7,
											0x3A,
											1,
										},
										{ 0X2, 0x7, 110 },
										{ 0x54, 3898373, f[o(y(-1263), 10833231782776)] },
										{ 0X23, 0X5, 0x4 },
										{
											0X32,
											4,
											0X3B,
											0X1,
										},
										{ 0X2d, 1, f[o(y(-1276), 0x78B129fECbE)] },
										{ 0x28, 14437437, 0X5 },
										{
											0X28,
											14467841,
											0X7,
											1,
										},
										{
											0X58,
											5,
											0x19,
											0X1,
										},
										{ 0X54, 9653459, 0X6 },
										{
											5,
											7,
											13,
											1,
										},
										{ 0x23, 2, 0X5 },
										{
											0x5,
											0X12,
											0X48,
											1,
										},
										{ 0X34, 0x8, 0X1 },
										{ 21, 1, 0x9 },
										{
											0X5,
											15,
											0X2f,
											1,
										},
										{ 52, 0XC, f[o(y(-1271), 0xC3DCb1bA204)] },
										{ 73, 0X5, 3 },
										{ 81, 2, 0xb },
										{ 0x12, 14437437, 0x7 },
										{ 0x10, 3, 6 },
										{ 53, 0xf, 0x13 },
										{
											68,
											1,
											0X53,
											0x1,
										},
										{ 22, 0X3, 0X1 },
										{ 25, 4, 0 },
										{ 13, 1, 12 },
										{ 0x25, 0X1, 0X1 },
										{
											0x56,
											0x3,
											0x16,
											0x1,
										},
										{ 15, 3, 0X1 },
										{ 0x43, 1, 4 },
										{ 0X3C, 0X4, 10 },
										{ 0X6, 0X1, 0X1 },
										{ 26, 14437437, 5 },
										{ 27, 0X2, 0x1 },
										{ 22, 4, 0X1 },
										{ 74, 0x2, 15 },
										{
											23,
											7,
											9,
											1,
										},
										{ 52, 0X2, f[o(y(-0X54B), 26193003993236)] },
										{
											0xa,
											1,
											60,
											0x1,
										},
										{ 0X20, 0x3, 0X2 },
										{ 0X55, 0x3, 0x8 },
										{ 0x41, 0X2, 0Xc },
										{
											5,
											0x11,
											65,
											1,
										},
										{ 15, 0x5, 0X3 },
										{
											0X1f,
											8,
											0X59,
											0x1,
										},
									},
									{
										{ 36, 2, 1 },
										{ 14, 1, 0x41 },
										{ 54, 0X2, 0x63 },
										{ 11, 1, 0x3 },
										{ 0x2B, 1, 0X41 },
										{ 2, 4, 0X24 },
										{ 0X44, 2, 10814768 },
										{ 25, 2, 0X7 },
										{ 0x15, 2, 11 },
										{ 0x53, 14437437, 15 },
										{
											57,
											14467841,
											0x25,
											1,
										},
										{ 0x33, 0x2, 0X7 },
										{ 0x32, 1, 0Xb },
										{ 16, 2, 2 },
										{ 56, 0X2, 10 },
										{ 0x33, 0X1, 109 },
										{ 14, 5, 7 },
										{ 0x34, 0XE, f[o(y(-0X532), 0X1D210e1Fe83e)] },
										{
											0x58,
											0X4,
											33,
											0x1,
										},
										{
											0x53,
											8732370,
											51,
											0X1,
										},
										{ 57, 0x934cd3, 0X18 },
										{
											51,
											0x4,
											0x46,
											1,
										},
										{ 0x38, 1, 9 },
										{
											0x4f,
											0x1,
											0X4d,
											1,
										},
										{ 52, 22, f[o(y(-0X531), 0X104217ED2BF0)] },
										{ 0X49, 0x4, 0x11 },
										{ 45, 0X2, f[o(y(-0x505), 0x1b801A921dF5)] },
										{ 9, 0X1, 24 },
										{
											18,
											0xA2d191,
											27,
											0X1,
										},
										{
											51,
											6,
											5,
											1,
										},
										{ 0X2e, 0x1, 0x41 },
										{ 0X46, 4, -0x1 },
										{ 0x55, 0x1, 5 },
										{ 0X36, 0x4, 90 },
										{ 0x2E, 4, 8 },
										{ 63, 3, 2 },
										{
											0X32,
											0X3,
											43,
											1,
										},
										{ 36, 1, 0X1 },
										{ 52, 1, 10 },
										{
											23,
											0X6,
											87,
											1,
										},
										{ 40, 0X934CD3, 0X5 },
										{
											0X17,
											0X3,
											0X23,
											1,
										},
										{
											0x5,
											0Xa,
											0x51,
											0X1,
										},
										{
											5,
											0x6,
											39,
											1,
										},
										{
											44,
											0X1,
											48,
											1,
										},
										{ 0X10, 28, 21 },
										{ 13, 0X2, 7 },
										{ 0X25, 2, 0X2 },
										{ 4, 0x1, 3 },
										{ 0X2, 0x3, 16 },
										{ 0xE, 0x2, 5 },
										{ 24, 0x2, 4 },
										{ 32, 4, 0 },
										{ 0Xf, 0X4, 16 },
										{ 2, 0X5, 0X77 },
										{ 32, 2, 0X1 },
										{ 26, 3898373, f[o(y(-1340), 0x123C31857Ff8)] },
										{ 66, 0x3, 10 },
										{ 0X30, 0x4, 0x10 },
										{ 0X2F, 0X1, 0x8 },
										{ 54, 0X1, 0X10 },
										{ 14, 4, 7 },
										{ 0x1B, 1, 0 },
										{
											0X56,
											8,
											0Xa,
											0X1,
										},
										{
											0X5,
											3,
											82,
											1,
										},
										{ 35, 0x4, 0x5 },
										{ 33, 0x3, 0x5 },
										{ 78, 1, 3 },
										{ 22, 2, 5 },
										{ 43, 5, 5 },
										{ 0X54, 14437437, 0X1 },
										{ 0x30, 0x5, 3 },
										{
											0x33,
											5,
											54,
											1,
										},
										{ 0x1, 0x5, 4 },
										{ 0x45, 0x1, 4 },
										{ 53, 0X6, 0x12 },
										{
											23,
											8,
											29,
											1,
										},
										{
											0X32,
											0X8,
											0x26,
											1,
										},
										{
											50,
											0X5,
											69,
											1,
										},
										{ 0X18, 0X4, 0 },
										{
											84,
											0X853ed2,
											86,
											0x1,
										},
										{ 35, 0X3, 0x1 },
										{ 32, 0X1, 0X1 },
										{
											0X32,
											0x7,
											11,
											1,
										},
										{
											0X1F,
											6,
											0X31,
											0x1,
										},
									},
								}, 89, 68), J, J() or _ENV, G, io or sY[f[o(y(-0x52A), 0x1CeA4423eA3)]], H, T, Z, W, w, { [0X1] = W(f[o(y(-0x52C), 0x1E28835Dc47B)], ...), ... }, kf, ...);
							end;
						end;
					end;
				end;
			end;
			if F == 0 then
				break;
			end;
		end;
	end, a = function(y)
		return function(f)
			setfenv(y[I], setmetatable(f, { __index = _G }));
			return function(...)
				return y[I](...);
			end;
		end;
	end }):a())({
	h = _G,
	Q = assert,
	m = coroutine,
	M = debug,
	H = error,
	J = getfenv,
	T = getmetatable,
	N = ipairs,
	Y = load,
	O = loadstring,
	q = math,
	w = newproxy,
	L = next,
	X = pcall,
	W = select,
	G = setfenv,
	Z = setmetatable,
	u = string,
	sY = table,
	kf = tonumber,
	tq = tostring,
	bO = type,
	io = unpack,
	Rc = xpcall,
}))(...);