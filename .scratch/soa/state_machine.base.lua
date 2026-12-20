-- obfuscated by Prometheus0x5b
local V = newproxy();
return ((({ [V] = function(...)
		local V;
		local function R(R)
			local A;
			local k = BL.unpack or Pe;
			local function g(...)
				return { n = q("#", ...), ... };
			end;
			local function v(k)
				if k == 0X2e77 then
					A = g(V[R + 56027]);
					return nil;
				end;
			end;
			local a = 0x2e77;
			while a do
				a = v(a);
			end;
			if A then
				return k(A, 0x1, A.n);
			end;
		end;
		local A, k;
		local g;
		local v;
		local a;
		local f;
		local x;
		local function e(V)
			local R;
			local A = BL.unpack or Pe;
			local function k(...)
				return { n = q("#", ...), ... };
			end;
			local function g(A)
				if A == 2649 then
					R = k(((V * 0X19660D + 0X3C6ef35f)) % 4294967296);
					return nil;
				end;
			end;
			local v = 0xa59;
			while v do
				v = g(v);
			end;
			if R then
				return A(R, 1, R.n);
			end;
		end;
		local function j(V, R, A)
			local k;
			local g;
			local v;
			local a = BL.unpack or Pe;
			local function x(...)
				return { n = q("#", ...), ... };
			end;
			local function j(k, g, a)
				if k > 0x81ef then
					if 0xfD03 > k then
						if k == 39459 then
							g = (((((f * 2654435761) % 0X100000000 + V * 0x9E37) + R * 97) + A)) % 4294967296;
							return 27067, g, a;
						end;
					else
						if k == 0X15Fe3 then
							for V = 0x1, 7, 0x1 do
								g = e(g);
								a[V] = g;
							end;
							return 0X205C, g, a;
						end;
					end;
				else
					if k > 176755e-1 then
						if k == 0X69Bb then
							a = {};
							return 90083, g, a;
						end;
					else
						if k == 8284 then
							v = x({
									((a[0X1] % 262144)) * 2 + 0x1,
									a[2] % 262144,
									a[0x3] % 65536,
									((a[4] % 0X40000)) * 0x2 + 0X1,
									a[0X5] % 0x400,
									a[6],
									a[7],
								});
							return nil, g, a;
						end;
					end;
				end;
			end;
			local p = 0x9A23;
			while p do
				p, k, g = j(p, k, g);
			end;
			if v then
				return a(v, 0x1, v.n);
			end;
		end;
		local function p(V, R)
			local A;
			local k;
			local g;
			local v = BL.unpack or Pe;
			local function a(...)
				return { n = q("#", ...), ... };
			end;
			local function f(A, k, v)
				if A > 0X8280 then
					if A < 438135e-1 then
						if A == 42893 then
							v = V[0XDD51e9];
							return 0XAEBE, k, v;
						end;
					else
						if 47850 > A then
							if A == 44734 then
								if v then
									for V = 1, #v, 0x1 do
										p(v[V], R);
									end;
								end;
								return nil, k, v;
							end;
						else
							if A == 50966 then
								if not k then
									g = a();
									return nil, k, v;
								end;
								return 23923, k, v;
							end;
						end;
					end;
				else
					if A > 10212 then
						if A < 0X4D15 then
							if A == 15543 then
								k = V[8732370];
								return 50966, k, v;
							end;
						else
							if A == 23923 then
								R[0X1] = R[0X1] + #V[3898373];
								return 4881, k, v;
							end;
						end;
					else
						if A == 4881 then
							R[2] = R[0X2] + k[1];
							return 0Xa78D, k, v;
						end;
					end;
				end;
			end;
			local x = 15543;
			while x do
				x, A, k = f(x, A, k);
			end;
			if g then
				return v(g, 0x1, g.n);
			end;
		end;
		local function o(V, g, v)
			local f;
			local e;
			local j;
			local p, c, t, r, l, n;
			local D, s, S, y, P;
			local C;
			local F;
			local B, I;
			local z;
			local b;
			local i = BL.unpack or Pe;
			local function K(...)
				return { n = q("#", ...), ... };
			end;
			local function U(f, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i)
				if f > 314895e-1 then
					if f > 0Xc59E then
						if f < 73468 then
							if f < 598175e-1 then
								if f == 0XD22a then
									b = K(g);
									return nil, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
							else
								if f == 0x10129 then
									for V = 0x1, p, 0X1 do
										local g, v = {}, 0;
										for f = 1, #D, 0x1 do
											local x = D[f];
											local e, p = 0, 1;
											for g = 0X1, x[0x3], 0x1 do
												v = v + 0x1;
												local f, o = 0X18, 4;
												if g == x[3] then
													f, o = x[4], x[5];
												end;
												local c = 2 ^ f;
												local t = 0;
												for V = 1, o, 0X1 do
													t = t * 0X40 + a[W[k[A(R(-0XdaC0), 26154761832797)]](j, z)];
													z = z + 0x1;
												end;
												local r = ((((F * s + B * S) + V * y) + v * C)) % 0x100000000;
												local l = r % 0x4000000;
												local n = ((l * l)) % 4294967296;
												F = (((n + B) + V)) % 4294967296;
												B = (((r + F) + v)) % 0X100000000;
												e = e + ((((t - ((F * P + B)) % c)) % c)) * p;
												p = p * 0x1000000;
											end;
											for V = x[0X1], x[2], 1 do
												local R = c[V];
												local A = e % R;
												e = ((e - A)) / R;
												g[V] = A;
											end;
										end;
										local f = {};
										f[1] = g[0x1] + 0x1;
										local e, p = g[0X2], g[0X3];
										for V = 1, e, 1 do
											local R = g[0x3 + V];
											local A = x[V];
											if p % 0X2 == 1 then
												f[A] = l[(R - r[V]) + 0X1];
											else
												f[A] = R + t[V];
											end;
											p = ((p - p % 2)) / 0X2;
										end;
										local o = n[V];
										if o then
											f[0x4A650f] = o;
										end;
										I[V] = f;
									end;
									return 0X5B99, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
							end;
						else
							if 0X14456 > f then
								if f == 81103 then
									F = ((v[0x6] + g * 7919)) % 0x100000000;
									return 0X87A1, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
							else
								if f == 0x14bDd then
									c, t, r, l, n, D = e[0X3], e[0x4], e[0x5], e[6], e[7], e[8];
									return 35383, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
							end;
						end;
					else
						if f > 0x918b then
							if 432565e-1 > f then
								if f == 39135 then
									if i then
										for V = 0X1, #i, 1 do
											g = o(i[V], g + 0X1, v);
										end;
									end;
									return 0xd22a, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
							else
								if f == 47378 then
									j = V[3898373];
									return 28258, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
							end;
						else
							if f < 35052 then
								if f == 0X87A1 then
									B = ((v[0x7] + g * 0X19919)) % 0X100000000;
									return 0X42E2, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
							else
								if f == 0x8A37 then
									s, S, y, P, C = v[1], v[0x2], v[0x3], v[4], v[0X5];
									return 0X13ccF, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
							end;
						end;
					end;
				else
					if f < 180165e-1 then
						if f < 5939 then
							if f == 0xf27 then
								if not e then
									b = K(g);
									return nil, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
								return 47378, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
							end;
						else
							if f > 125605e-1 then
								if f == 0X42E2 then
									I, z = {}, 1;
									return 0X10129, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
							else
								if f == 7999 then
									i = V[0xDD51e9];
									return 39135, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
							end;
						end;
					else
						if f > 23875 then
							if f < 262795e-1 then
								if f == 0X5eED then
									e = V[8732370];
									return 3879, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
							else
								if f == 0x6e62 then
									p = e[1];
									return 84957, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
							end;
						else
							if f > 0x52bC then
								if f == 23449 then
									V[3898373] = I;
									return 0X49df, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
							else
								if f == 18911 then
									V[0x853eD2] = nil;
									return 0x1f3f, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z, i;
								end;
							end;
						end;
					end;
				end;
			end;
			local E = 24301;
			while E do
				E, f, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z = U(E, f, e, j, p, c, t, r, l, n, D, s, S, y, P, C, F, B, I, z);
			end;
			if b then
				return i(b, 0X1, b.n);
			end;
		end;
		local function c(V, R, A)
			local k;
			local g;
			local v;
			local a;
			local f = BL.unpack or Pe;
			local function x(...)
				return { n = q("#", ...), ... };
			end;
			local function e(k, g, v, f)
				if k < 33843 then
					if 0X5059 > k then
						if k < 8625 then
							if k == 3985 then
								for R = 0x1, #V, 1 do
									local A = V[R];
									for V = 1, #A, 0X1 do
										local R = A[V];
										local k = R[0X3];
										if R[4] then
											k = g[k];
										end;
										g[R[0x1]][R[0X2]] = k;
									end;
									V[R] = nil;
								end;
								return 0X166f4, g, v, f;
							end;
						else
							if k == 13265 then
								a = x(v);
								return nil, g, v, f;
							end;
						end;
					else
						if 29893 > k then
							if k == 27873 then
								for V = 0X1, R, 1 do
									g[V] = {};
								end;
								return 0xf91, g, v, f;
							end;
						else
							if k == 31913 then
								o(v[1], 0X1, j(f[0X1], f[2], v[2]));
								return 0X33D1, g, v, f;
							end;
						end;
					end;
				else
					if k < 437875e-1 then
						if k > 0X99B9 then
							if k == 0xa7B5 then
								g = {};
								return 0X6ce1, g, v, f;
							end;
						else
							if k == 0x8bBD then
								p(v[1], f);
								return 31913, g, v, f;
							end;
						end;
					else
						if k < 68267 then
							if k == 44642 then
								f = { 0, 0 };
								return 0X8BBd, g, v, f;
							end;
						else
							if k == 91892 then
								v = g[A];
								return 44642, g, v, f;
							end;
						end;
					end;
				end;
			end;
			local c = 0Xa7B5;
			while c do
				c, k, g, v = e(c, k, g, v);
			end;
			if a then
				return f(a, 0X1, a.n);
			end;
		end;
		local t = 0x1;
		while true do
			if t <= 0X5 then
				if t <= 2 then
					if t <= 0X1 then
						if t == 0x1 then
							V = {
									")/DihelE0KsS=",
									")LVSvRB/b",
									")fy==",
									";$o`[W85V",
									";A7dGM]-&o6I:8U_H3PkP@:X/4MAV8kV#o_n()>W5SKN16?a_S4u<bLG_.:As8bb[I1j*pOj.esgc4+Iu2PNaQH8G8Qr$5hjLGMdLSbP;Kk;nR_;^#\"nbtu+5[jm@QIt3r.\\>\'g:RZK%lmu@jg3&H/6!%9\"rU=K=X\\\'-ADic(C3d:g)].W7FXYFXcK7R@gA-Mu\\Pe!uQ;>[WI-1fc5$T8Pjme3m@=/cJ<bc<SAX/IED0`R!ILGh%hE1NXJ)5Zic5$DL:-ON$2#;7b8;G,aShs*+/]I+Q\'r8*%>sOqCkfP;Bq29&o(S$K&A\\4j$;PE:]_6hj9!soa;T$H%Tp+KE*?Y7KRD,[NGd,tYe<\"WES)Thf#Q1V.I?\\UEp+9cQ(I4lV/``Z%3X3lET3P;Z$X2,k_MMjlHd$hu+ZgSf\\WSd\"#gNm8F&9g%!;t-[u;-h0R;V]a4tu/2>CGYepXiZef?BlZMsbXJIP!p#aR3%p6<\"mY_27BVnn9JGHX5FZ52a<,dKfh3\'REfh!)j.pk1gZ<Z)7Vh!PMKiA3(RBXD\'>D/*@a,loDLUg4\'5+4D4BZ=pR>l\'k*i-F@-(*(&9!m,$rl01mU.M6eY2KU_Dp\\d_U]d-L.\\nGD2XTG7.3@Bbfa)jH9MT&,1ff`?G_oGKY_^oMO%k%cXIk]oc4r4\'\\3_RacW!q3lqT?\"iE7tqkd;r_M>p`%*4;LmEZ/N^2VnZuLR3&A?E,@Q.g_7%N\'(>n.^fA<l,?aLr3[`+#4\"&OS9$:m<+;Q,9pNY>;;crV<VBqDfVSAe7\\MU)Q5)sg*mks8/<r`9,sb&pg]]+CSchng.=a).i1P(f7C*/gpF^VhWZ2E>`h+AE&c@/ctSB<mA>\'tF[frdq\"N$j)k5=!(O]D1s=q(bKo89nWfJ-9`h+-iebRIb\\KR^tH*f[OO#AMGr?\'E&\"Cb`a,di\"bAbr)n\'0&Q+m`,+kN]7e,\';bA(_Y\'qV%cYAJ)8Gmjk0&O?r5cgiuba&SN:n?67Ndr)@D*\'QZL7S)km/BMa<,r<*;0VrGo6?IjWTBh]^^\"EYqQ)m*+PAGR#%:Y@b,6KSNbaYc\\XB`XEl`CG%$-aQi.J2qN@\"GB",
									")UVjuo5W9bT+p8k4GAJPib8cMGtjm9mUDMdcWK1zYtKh=",
									")sA2siIxtmOw2Z7ALJTpovrdDgiUbl0l=",
									";u*NSL^oN",
									";",
									";kH",
									")rIEyEg==",
									")2r1s",
									")CVvnAFPsgOV3csxMhccg16zxp4bL17WVJBz=",
									";>bh!a",
									")QjFYrIjAMR==",
									")skhESN2r",
									";\'JjCJK_aFN=E/",
									")XQtuoUk=",
									")3uFXFpH=",
									")xMInImH=",
									";q]seGY]LK",
									";I_",
									")ihDuKy==",
									")kNdegQz=",
									")yVaM",
									")dn8/9yQz9R==",
									")Q3Wg9KSf",
									")qM+Mgg==",
									";EXsFhA!uDb`c2X]!Z_!g3^TlfI]t_2t@8E&f\"_.K5:\'A4A6S\"BYL",
									";6&",
									")0R==",
									";o&(JZC%7",
									";K<kCJUP",
									")qy==",
									")Wy==",
									";8]`u\"lI@?sc^Z#;a;,]<P^EO&e0:NnI\"U",
									";5iGk",
									")txycOUnfoR==",
									")wLOC2Vs=",
									";QM",
									")6/482LtdQR==",
									";\"Dp2J;q;",
									")doAJh3S=",
									";D#iP,",
									")RIwuO4eexD1drw/ONEKlQB4IffeJC/g7JkFd60cpdt8r65tvMjXru8iD4ZMHHZ8/Aj66jsMpTxavMRuK1xnzXg==",
									";;\'Yc`",
									")rbjCWKh1/R==",
									";1iRYUku4\\Q2I",
									")l9r2USmOcR==",
									")YVGvh+9u",
									")n8+5rl50",
									")Wueh9ot/v2QGkOwkT9TDlXuDAPYqID4Y7kwQ8bcF4u0unNj3FQ+NkTXCTcmQnaTG",
									")KZ+WYnuPhfvcY8TeVEZiEKVjEhliNIXvevwYIZN=",
									")oJENEjmUHKxr3neAWMH=",
									")3Vkp2o0=",
									")BXeHAxaqHKZQSy==",
									")JXWn4Cwza/2lSBvculmwrj4k+R==",
									";n4",
									")DSN2My==",
									")rgYezbEp",
									";cP]\\3",
									")8Ly=",
									";U(^t+6#5",
									";P0YW%p6iC_",
									")JXQYGIqIcXId1KoZIHQz0NbK0d63IbzgwNXYziVwVwpTOHYNUt9mXgMDUhZ+x7++NDf=",
									")jbO+dB==",
									")KB20uR==",
									")gzC2Ey==",
									";DH",
									")DS2f6hu58y==",
									";-#8P\"biM*",
									";3[",
									")b35G3ryLg1mR/1mWPy==",
									";,TphVTl0+fc;^/\'L);HSG=",
									";aDoWKA)U^m@25Z?=Q]YV1\"l6",
									")tAPQnSWDcR==",
									";Zmd,",
									")WPvxHNwryjbE3hRZH9y0ng==",
									")wgBY5gufMKK9TnNtVbwQ+Wi91FQ+pl464dgvVc1uHz2/36NuCgUOUFtu",
									";D0",
									")f++lV4LU",
									";;-,5H",
									";0?gJ`fH",
									")CRRtiUY=",
									")DQ/K9R==",
									";ib",
									";Nd1W;fI>L",
									";Ao.UWDcE(^35^%[1DKJXFo\'.C0f[^=7&7pcHDk6@8&uY$g`T3ToSf62/pjCKZB(X",
									";ufe?FGmu\'\"]R!\"ELa&n<POG6",
									";A7;lb6>MQVGS7\"UF%+OFe\"",
									";20jq_",
									")YKLPSUs=",
									")Gg==",
									";b-ueY>dmP$;^R7",
									";\\Pe?PHsI",
									";i^1iFlnJVZ+A",
									")/UhrkzS=",
									";;AM_Z;C*",
								};
							t = 2;
						end;
					else
						if t == 0x2 then
							for R, A in w({ { 1, 98 }, { 0X1, 0XD }, { 0xe, 98 } }) do
								while A[0X1] < A[0x2] do
									V[A[1]], V[A[2]], A[1], A[2] = V[A[0X2]], V[A[0X1]], A[0x1] + 1, A[0x2] - 1;
								end;
							end;
							t = 3;
						end;
					end;
				else
					if t <= 0x3 then
						if t == 3 then
							do
								local R = W.sub;
								local A = Zq;
								local k = N.floor;
								local g = W.char;
								local v = W.len;
								local a = {
										W = 0x21,
										["6"] = 23,
										w = 0x19,
										P = 0X2b,
										v = 0xB,
										l = 20,
										A = 10,
										r = 0x39,
										O = 0X31,
										K = 39,
										b = 0x23,
										V = 0X37,
										e = 0Xe,
										H = 0x24,
										k = 0xc,
										g = 16,
										p = 26,
										u = 58,
										Z = 0X1d,
										n = 59,
										["7"] = 0xd,
										["8"] = 0x29,
										["0"] = 28,
										d = 37,
										q = 0X1,
										N = 0X28,
										G = 9,
										["4"] = 61,
										h = 52,
										["1"] = 24,
										i = 18,
										M = 0x3E,
										T = 7,
										["3"] = 0X3,
										B = 0X20,
										["/"] = 0x35,
										S = 44,
										L = 38,
										R = 0,
										f = 0X4,
										j = 0x15,
										["9"] = 0X3F,
										x = 0X5,
										z = 0X38,
										["+"] = 0x32,
										o = 0X33,
										J = 0xF,
										E = 34,
										c = 0X2D,
										C = 47,
										I = 22,
										t = 0X11,
										U = 42,
										["5"] = 31,
										m = 0X13,
										F = 46,
										["2"] = 27,
										D = 6,
										a = 2,
										s = 8,
										Y = 60,
										Q = 30,
										X = 54,
										y = 48,
									};
								local f = BL.concat;
								local x = V;
								local e = BL.insert;
								local j = {
										L = 0x23,
										["1"] = 5,
										["9"] = 0X52,
										V = 0x20,
										D = 59,
										X = 0X41,
										[")"] = 0x54,
										m = 33,
										["]"] = 64,
										J = 16,
										["^"] = 0x35,
										[";"] = 0x1F,
										["5"] = 0X6,
										c = 25,
										K = 13,
										q = 0x14,
										T = 0,
										H = 11,
										U = 28,
										B = 0x3,
										["."] = 0XA,
										e = 0X38,
										r = 0X9,
										b = 30,
										["\'"] = 0x50,
										h = 41,
										["-"] = 55,
										Q = 0X32,
										i = 0X11,
										d = 34,
										["6"] = 0x4c,
										o = 0x3d,
										C = 0x1b,
										["%"] = 0X3f,
										F = 0X3E,
										_ = 0X15,
										W = 0X17,
										["7"] = 51,
										["&"] = 14,
										u = 0X28,
										["`"] = 74,
										["8"] = 66,
										["@"] = 0x13,
										S = 0x4,
										l = 0X39,
										["3"] = 48,
										["#"] = 0X43,
										["+"] = 0x36,
										["\""] = 0X4B,
										Y = 60,
										["/"] = 0XC,
										["["] = 0X2d,
										[","] = 0X12,
										t = 58,
										["0"] = 0X26,
										f = 0X44,
										E = 47,
										a = 0x7,
										[":"] = 83,
										A = 0X51,
										["?"] = 72,
										["("] = 0x31,
										j = 78,
										["*"] = 26,
										O = 0x49,
										I = 29,
										["="] = 0x8,
										M = 0x27,
										P = 24,
										g = 43,
										[">"] = 0x25,
										["4"] = 0x24,
										k = 0x4d,
										["<"] = 22,
										["!"] = 70,
										N = 44,
										["\\"] = 2,
										G = 15,
										R = 0X45,
										n = 42,
										s = 0x2E,
										["$"] = 0X1,
										Z = 0X4f,
										["2"] = 71,
										p = 52,
									};
								for V = 1, #x, 0X1 do
									local p = x[V];
									if A(p) == "string" then
										local A = R(p, 0X1, 1);
										if A == ")" then
											p = R(p, 2);
											local A = v(p);
											local j = {};
											local o = 0X1;
											local c = 0;
											local t = 0;
											while o <= A do
												local V = R(p, o, o);
												local v = a[V];
												if v then
													c = c + v * (0x40 ^ ((3 - t)));
													t = t + 0x1;
													if t == 0X4 then
														t = 0;
														local V = k(c / 65536);
														local R = k((c % 0X10000) / 0x100);
														local A = c % 0X100;
														e(j, g(V, R, A));
														c = 0;
													end;
												elseif V == "=" then
													e(j, g(k(c / 65536)));
													if o >= A or R(p, o + 0X1, o + 1) ~= "=" then
														e(j, g(k((c % 65536) / 256)));
													end;
													break;
												end;
												o = o + 1;
											end;
											x[V] = f(j);
										elseif A == ";" then
											p = R(p, 0X2);
											local A = v(p);
											local a = {};
											local o = 1;
											while o <= A do
												local V = (A - o) + 1;
												local v = V >= 0X5 and 5 or V;
												local f = 0;
												local x = v > 0X1;
												for V = 0, 0X4, 0X1 do
													local A;
													if V < v then
														local k = R(p, o + V, o + V);
														A = j[k];
														if not A then
															x = false;
															break;
														end;
													else
														A = 0x54;
													end;
													f = f * 85 + A;
												end;
												if x then
													local V = k(f / 16777216) % 0x100;
													local R = k(f / 0x10000) % 256;
													local A = k(f / 256) % 256;
													local x = f % 256;
													if v == 5 then
														e(a, g(V, R, A, x));
													elseif v == 0x4 then
														e(a, g(V, R, A));
													elseif v == 3 then
														e(a, g(V, R));
													elseif v == 0X2 then
														e(a, g(V));
													end;
												end;
												o = o + v;
											end;
											x[V] = f(a);
										end;
									end;
								end;
							end;
							t = 4;
						end;
					else
						if t <= 4 then
							if t == 0x4 then
								do
									local V = Q({}, { [R(-55973)] = function(V, A)
												local k;
												local g;
												local v = BL.unpack or Pe;
												local function a(...)
													return { n = q("#", ...), ... };
												end;
												local function f(k, v)
													if k > 16560 then
														if 230775e-1 > k then
															if k == 20198 then
																g = a(v);
																return nil, v;
															end;
														else
															if k == 0x6565 then
																v = W[R(-55968)](A - 0x1);
																return 0x327a, v;
															end;
														end;
													else
														if k == 0x327A then
															V[A] = v;
															return 0x4EE6, v;
														end;
													end;
												end;
												local x = 0X6565;
												while x do
													x, k = f(x, k);
												end;
												if g then
													return v(g, 1, g.n);
												end;
											end });
									local g = 2;
									local v = 0;
									local a = N[R(-55975)];
									local f = W[R(-0XDaa0)];
									local x = {};
									local function e()
										local V;
										local R;
										local A;
										local k = BL.unpack or Pe;
										local function f(...)
											return { n = q("#", ...), ... };
										end;
										local function e(V, R, k)
											if V < 718985e-1 then
												if V < 0xAEBb then
													if V == 0x59B6 then
														k = x[R];
														return 77301, R, k;
													end;
												else
													if V == 0X103C0 then
														A = f(k);
														return nil, R, k;
													end;
												end;
											else
												if V < 0x13751 then
													if V == 0X12DF5 then
														x[R] = nil;
														return 66496, R, k;
													end;
												else
													if V < 836115e-1 then
														if V == 82093 then
															if #x == 0 then
																v = ((v * 33 + 25715432173555)) % 35184372088832;
																repeat
																	g = (g * 186) % 257;
																until g ~= 1;
																local V = g % 0x20;
																local R = 13 - ((g - V)) / 0X20;
																local A = (a(v / 0X2 ^ R) % 4294967296) / 0x2 ^ V;
																local k = a((A % 1) * 4294967296) + a(A);
																local f = k % 0X10000;
																local e = ((k - f)) / 65536;
																x = {
																		f % 256,
																		((f - f % 0X100)) / 0X100,
																		e % 256,
																		((e - e % 256)) / 0x100,
																	};
															end;
															return 85130, R, k;
														end;
													else
														if V == 85130 then
															R = #x;
															return 22966, R, k;
														end;
													end;
												end;
											end;
										end;
										local j = 82093;
										while j do
											j, V, R = e(j, V, R);
										end;
										if A then
											return k(A, 1, A.n);
										end;
									end;
									local j = {};
									k = Q({}, { [R(-55973)] = j, [R(-56018)] = nil });
									function A(A, k)
										local a;
										local f;
										local p = BL.unpack or Pe;
										local function o(...)
											return { n = q("#", ...), ... };
										end;
										local function c(a, p)
											if 211525e-1 > a then
												if a == 15704 then
													p = j;
													return 0x8caA, p;
												end;
											else
												if a < 313055e-1 then
													if a == 26601 then
														f = o(k);
														return nil, p;
													end;
												else
													if a == 0x8cAa then
														if (p[k]) then
															f = o(k);
															return nil, p;
														else
															x = {};
															local a = V;
															v = k % 0X200000000000;
															g = k % 255 + 0X2;
															local f = #A;
															local j = {};
															local o = 0x5e;
															local c = W[R(-0XDa7c)];
															for V = 1, f, 1 do
																o = (((c(A, V) + e()) + o)) % 256;
																j[V] = a[o + 1];
															end;
															p[k] = BL[R(-56014)](j);
														end;
														return 0X67E9, p;
													end;
												end;
											end;
										end;
										local t = 15704;
										while t do
											t, a = c(t, a);
										end;
										if f then
											return p(f, 0x1, f.n);
										end;
									end;
								end;
								t = 5;
							end;
						else
							if t == 5 then
								g = {
										k[A(R(-0XDAae), 0x119dBe980021)],
										k[A(R(-0xda91), 0xA62eB1DdD35)],
										k[A(R(-55944), 27085427661088)],
										k[A(R(-56006), 34241362798449)],
										k[A(R(-55948), 20722704751746)],
										k[A(R(-0XDa9e), 28430388739033)],
										k[A(R(-56026), 33231803388080)],
										k[A(R(-0xDA7d), 0XD0f1092EE83)],
										k[A(R(-0xDA89), 0X5FDA21B2Fe4)],
										k[A(R(-0xdaAC), 0x104839b12c20)],
										k[A(R(-55947), 8967742916297)],
										k[A(R(-0xDaCb), 32150263330383)],
										k[A(R(-55940), 0X2aCe63Cedd5)],
										k[A(R(-55929), 12056445358845)],
										k[A(R(-55972), 8613547816256)],
										k[A(R(-0xdAD0), 10913824840231)],
										k[A(R(-56005), 4884418145981)],
										k[A(R(-0xdaAF), 0x14edBf80A5D6)],
										k[A(R(-0XDaB0), 0xB6544d26EcA)],
										k[A(R(-56002), 18357770452147)],
										k[A(R(-0xDab5), 0X12e066B0EF29)],
										k[A(R(-0xda95), 15444304600645)],
										k[A(R(-0xDa8e), 3278109565601)],
										k[A(R(-55961), 11554330239165)],
										k[A(R(-0xDA9a), 21938913374273)],
										k[A(R(-55987), 0x856abB5254b)],
										k[A(R(-55941), 0x1a593b59D7b5)],
										k[A(R(-0xDaD8), 0X1Eb9A559caee)],
										k[A(R(-55974), 16507780704733)],
										k[A(R(-55952), 5046531312212)],
										k[A(R(-56023), 0X1b9cEf6f2edC)],
										k[A(R(-0XDAd6), 0x8784344Ed5b)],
										k[A(R(-0XDAB2), 5234810891253)],
										k[A(R(-0XDAba), 0X1b6b7E6317bf)],
										k[A(R(-55960), 363502625979)],
										k[A(R(-0xDA80), 17080253295222)],
										k[A(R(-0XDa9b), 0X1002f5ef56d1)],
										k[A(R(-55992), 0X166e5D29e0ea)],
										k[A(R(-0xDAc4), 0x145c1003d43d)],
										k[A(R(-55942), 0x9601A8385c3)],
										k[A(R(-0xDAc7), 6205770317295)],
										k[A(R(-0xdaA9), 17590307133160)],
										k[A(R(-55997), 34724178574313)],
										k[A(R(-56012), 0x143E47994408)],
										k[A(R(-0xDa7E), 2627153397706)],
										k[A(R(-55943), 0xC4F48ea9dab)],
										k[A(R(-0XDab4), 2968672627795)],
										k[A(R(-0xdA96), 0X17e5dDC5fc7b)],
										k[A(R(-55946), 29100632711479)],
										k[A(R(-0xDa7A), 0x11CBafcF9cbf)],
										k[A(R(-0Xdad9), 24849009483288)],
										k[A(R(-0xDAbF), 19650384567966)],
										k[A(R(-0Xda7b), 33664092491491)],
										k[A(R(-55964), 0X156F0101AD1C)],
										k[A(R(-55996), 0x1F08F0CC61Ce)],
										k[A(R(-0Xda92), 0xB51cA08367)],
										k[A(R(-0XDa8D), 0XFebe961A87F)],
										k[A(R(-55956), 0X106D2c91fB47)],
										k[A(R(-55935), 0xDff5924423c)],
										k[A(R(-0xDaB1), 23225627542637)],
										k[A(R(-56015), 7084445528695)],
										k[A(R(-55967), 26588051306153)],
										k[A(R(-56001), 10158155788594)],
										k[A(R(-55951), 0X2E300E82B2f)],
										k[A(R(-0XdaAA), 8041220533839)],
										k[A(R(-56013), 19953752276474)],
										k[A(R(-0xDAc8), 0x1656BA86070E)],
										k[A(R(-0XDAd4), 0X258dA77ca5d)],
									};
								t = 6;
							end;
						end;
					end;
				end;
			else
				if t <= 8 then
					if t <= 0x6 then
						if t == 0x6 then
							v = k[A(R(-55969), 14002661615271)];
							t = 0x7;
						end;
					else
						if t <= 0X7 then
							if t == 0x7 then
								a = {};
								t = 8;
							end;
						else
							if t == 8 then
								f = 0;
								t = 0X9;
							end;
						end;
					end;
				else
					if t <= 9 then
						if t == 0x9 then
							for V = 0x1, 64, 1 do
								local R = v:byte(V);
								a[R] = V - 0X1;
								f = f + R;
							end;
							t = 10;
						end;
					else
						if t <= 0xA then
							if t == 10 then
								x = {
										5,
										2,
										3,
										4,
									};
								t = 11;
							end;
						else
							if t == 11 then
								return ((function(V, R, A, k, v, a, f, x, e, j, p, o, ...)
									local c;
									local t, r, l, n, D, s, S, y, P, C, F, B, I, z, b, i, K, U, E, d, VV, VR, VY, VA, Vk, VH, Vg, Vv, Va, VO, VW, Vf, VG, Vx, Ve, VJ, Vj, Vp, VX, Vo, Vc, VN, Vt, Vr, Vl, Vn, VD, Vw, VT, VQ, Vm, Vs, VS, Vh, Vy, VL, VP, VC, Vq, VF, VM, VB, VI, Vz, Vb, Vi, VZ, VK;
									local VU, VE;
									local Vu;
									local Vd;
									local RV, RR;
									local RY, RA;
									local Rk, RH;
									local Rg;
									local Rv;
									local Ra;
									local RO;
									local RW;
									local Rf;
									local RG;
									local Rx;
									local Re;
									local function RJ(...)
										local V;
										local R = BL.unpack or Pe;
										local function A(...)
											return { n = q("#", ...), ... };
										end;
										local function k(R, ...)
											if R == 95077 then
												V = A({ [-15125997] = RY(S, ...), ... });
												return nil, ...;
											end;
										end;
										local g = 95077;
										while g do
											g = k(g, ...);
										end;
										if V then
											return R(V, 1, V.n);
										end;
									end;
									local Rj;
									local Rp;
									local RX;
									local Ro;
									local Rc;
									local RN;
									local Rt;
									local Rr;
									local function Rl(V)
										local function R(R)
											if R == 72434 then
												RR(VR .. Rv(V), 0);
												return nil;
											end;
										end;
										local A = 72434;
										while A do
											A = R(A);
										end;
									end;
									local function Rn()
										local V;
										local R;
										local A;
										local k = BL.unpack or Pe;
										local function g(...)
											return { n = q("#", ...), ... };
										end;
										local function v(V, R, k)
											if V < 36417 then
												if 12612 > V then
													if V == 10011 then
														k = Rc[R];
														return 57621, R, k;
													end;
												else
													if V == 15213 then
														if not R then
															A = g(Ro);
															return nil, R, k;
														end;
														return 10011, R, k;
													end;
												end;
											else
												if V < 60579.5 then
													if V == 57621 then
														if not k then
															k = { [C] = 0, [F] = 0 };
															Rc[R] = k;
														end;
														return 63538, R, k;
													end;
												else
													if V < 70264 then
														if V == 63538 then
															A = g(k);
															return nil, R, k;
														end;
													else
														if V == 76990 then
															R = Rf and Rf();
															return 15213, R, k;
														end;
													end;
												end;
											end;
										end;
										local a = 76990;
										while a do
											a, V, R = v(a, V, R);
										end;
										if A then
											return k(A, 1, A.n);
										end;
									end;
									local function RD(V, R)
										local A;
										local k;
										local g = BL.unpack or Pe;
										local function v(...)
											return { n = q("#", ...), ... };
										end;
										local function a(A, g)
											if A < 53955.5 then
												if 26257.5 > A then
													if A == 9272 then
														k = v(V[g]);
														return nil, g;
													end;
												else
													if A == 43243 then
														if R == 0 then
															k = v(nil);
															return nil, g;
														end;
														return 64668, g;
													end;
												end;
											else
												if 81202.5 > A then
													if A == 64668 then
														g = (V[C] - R) + 1;
														return 97737, g;
													end;
												else
													if A == 97737 then
														if g < 1 then
															k = v(nil);
															return nil, g;
														end;
														return 9272, g;
													end;
												end;
											end;
										end;
										local f = 43243;
										while f do
											f, A = a(f, A);
										end;
										if k then
											return g(k, 1, k.n);
										end;
									end;
									local function Rw(V, R)
										local A;
										local k;
										local g = BL.unpack or Pe;
										local function v(...)
											return { n = q("#", ...), ... };
										end;
										local function a(A, g)
											if A < 28494.5 then
												if 14830 > A then
													if A == 13058 then
														if R == 0 then
															k = v(RN);
															return nil, g;
														end;
														return 16602, g;
													end;
												else
													if A == 16602 then
														g = RD(V, R);
														return 40387, g;
													end;
												end;
											else
												if 69082.5 > A then
													if A == 40387 then
														if g then
															if not g[1] and (VU and g[2]) then
																g[1] = VU(g[2]);
															end;
															k = v(g[1]);
															return nil, g;
														end;
														return 97778, g;
													end;
												else
													if A == 97778 then
														if VU then
															k = v(VU(R + 1));
															return nil, g;
														end;
														return nil, g;
													end;
												end;
											end;
										end;
										local f = 13058;
										while f do
											f, A = a(f, A);
										end;
										if k then
											return g(k, 1, k.n);
										end;
									end;
									local function RT(V, R, ...)
										local A;
										local function k(k, g)
											local v;
											local a;
											local f = BL.unpack or Pe;
											local function x(...)
												return { n = q("#", ...), ... };
											end;
											local function e(v, f)
												if v < 46543 then
													if v == 29134 then
														if #V ~= A then
															RR(VA, 2);
														end;
														return 63952, f;
													end;
												else
													if 69817 > v then
														if v == 63952 then
															a = x(f);
															return nil, f;
														end;
													else
														if v == 75682 then
															f = R(k, g);
															return 29134, f;
														end;
													end;
												end;
											end;
											local j = 75682;
											while j do
												j, v = e(j, v);
											end;
											if a then
												return f(a, 1, a.n);
											end;
										end;
										local g;
										local v = BL.unpack or Pe;
										local function a(...)
											return { n = q("#", ...), ... };
										end;
										local function f(v, ...)
											if 69079 > v then
												if 56073 > v then
													if v == 46155 then
														g = a(Ra(V, k, ...));
														return nil, ...;
													end;
												else
													if v == 65991 then
														A = #V;
														return 46155, ...;
													end;
												end;
											else
												if 85904.5 > v then
													if v == 72167 then
														if R == nil then
															g = a(Ra(V, ...));
															return nil, ...;
														end;
														return 99642, ...;
													end;
												else
													if v == 99642 then
														if Zq(R) ~= VY then
															g = a(Ra(V, R, ...));
															return nil, ...;
														end;
														return 65991, ...;
													end;
												end;
											end;
										end;
										local x = 72167;
										while x do
											x = f(x, ...);
										end;
										if g then
											return v(g, 1, g.n);
										end;
									end;
									local function RQ(V)
										local R;
										local A;
										local k;
										local g;
										local v;
										local a = BL.unpack or Pe;
										local function f(...)
											return { n = q("#", ...), ... };
										end;
										local function x(R, A, k, g, a)
											if R < 73579.5 then
												if R > 37924 then
													if 51138.5 > R then
														if R == 43098 then
															if a > 0 then
																if k <= a then
																	v = f(VU(k + 1));
																	return nil, A, k, g, a;
																end;
																local V = RD(A, k - a);
																if V then
																	if not V[1] and (VU and V[2]) then
																		V[1] = VU(V[2]);
																	end;
																	v = f(V[1]);
																	return nil, A, k, g, a;
																end;
																v = f(VU(k + 1));
																return nil, A, k, g, a;
															end;
															return 32750, A, k, g, a;
														end;
													else
														if R == 59179 then
															a = g and g[5] or 0;
															return 87980, A, k, g, a;
														end;
													end;
												else
													if R < 17505.5 then
														if R == 2261 then
															if Zq(V) == VY then
																if VU then
																	v = f(VU(V));
																	return nil, A, k, g, a;
																end;
																v = f(nil);
																return nil, A, k, g, a;
															end;
															return 92766, A, k, g, a;
														end;
													else
														if R == 32750 then
															v = f(Rw(A, k));
															return nil, A, k, g, a;
														end;
													end;
												end;
											else
												if R < 94089 then
													if 90373 > R then
														if R == 87980 then
															if a == 0 and (A[C] > 0 and k > A[C]) then
																v = f(RR(Vk, 2));
																return nil, A, k, g, a;
															end;
															return 43098, A, k, g, a;
														end;
													else
														if R == 92766 then
															A = Rn();
															return 95412, A, k, g, a;
														end;
													end;
												else
													if R > 96736.5 then
														if R == 98061 then
															g = RD(A, 1);
															return 59179, A, k, g, a;
														end;
													else
														if R == 95412 then
															k = RV(V) or 1;
															return 98061, A, k, g, a;
														end;
													end;
												end;
											end;
										end;
										local e = 2261;
										while e do
											e, R, A, k, g = x(e, R, A, k, g);
										end;
										if v then
											return a(v, 1, v.n);
										end;
									end;
									local function Rm(V, R)
										local A;
										local k;
										local g = BL.unpack or Pe;
										local function v(...)
											return { n = q("#", ...), ... };
										end;
										local function a(A, g)
											if 85669 > A then
												if A > 20345.5 then
													if 59517 > A then
														if A == 33432 then
															k = v(V);
															return nil, g;
														end;
													else
														if A == 85602 then
															if Rp[V] then
																RR(Vv, 2);
															end;
															return 85736, g;
														end;
													end;
												else
													if A == 7259 then
														if Zq(V) == VH then
															local A = RD(g, 1);
															local a = A and A[5] or 0;
															if a > 0 then
																if V <= a then
																	k = v(VE(V + 1, R));
																	return nil, g;
																end;
																V = V - a;
															end;
															if V == 0 then
																RN = R;
																k = v();
																return nil, g;
															end;
															local f = RD(g, V);
															if f then
																f[1] = R;
																if VE and f[2] then
																	VE(f[2], R);
																end;
																k = v(f[2]);
																return nil, g;
															end;
															if VE then
																k = v(VE(V + 1, R));
																return nil, g;
															end;
															RR(Vg, 2);
														end;
														return 85602, g;
													end;
												end;
											else
												if A < 88991.5 then
													if A == 85736 then
														if VE then
															VE(V, R);
														end;
														return 95570, g;
													end;
												else
													if A > 93908.5 then
														if A == 95570 then
															for A = 1, g[C], 1 do
																if g[A][2] == V then
																	g[A][1] = R;
																end;
															end;
															return 33432, g;
														end;
													else
														if A == 92247 then
															g = Rn();
															return 7259, g;
														end;
													end;
												end;
											end;
										end;
										local f = 92247;
										while f do
											f, A = a(f, A);
										end;
										if k then
											return g(k, 1, k.n);
										end;
									end;
									local function Rs(V, R)
										local A, k;
										local g;
										local v = BL.unpack or Pe;
										local function a(...)
											return { n = q("#", ...), ... };
										end;
										local function f(A, k, v)
											if A < 50990.5 then
												if A == 40145 then
													g = a(k, v);
													return nil, k, v;
												end;
											else
												if A > 73038 then
													if A == 84240 then
														k, v = RW(V, R);
														return 61836, k, v;
													end;
												else
													if A == 61836 then
														if k and VE then
															VE(k, RN);
														end;
														return 40145, k, v;
													end;
												end;
											end;
										end;
										local x = 84240;
										while x do
											x, A, k = f(x, A, k);
										end;
										if g then
											return v(g, 1, g.n);
										end;
									end;
									local function RS(V, R)
										local A;
										local k;
										local g;
										local v;
										local a;
										local f;
										local x = BL.unpack or Pe;
										local function e(...)
											return { n = q("#", ...), ... };
										end;
										local function j(A, k, g, v, a, x)
											if 31564 > A then
												if 13350 > A then
													if 7400.5 > A then
														if A == 6036 then
															k = Rn();
															return 58876, k, g, v, a, x;
														end;
													else
														if A == 8765 then
															if x then
																local R = x[4] or (x[3] and x[3][9653459]) or 0;
																f = e(RR(((Rt or Va)) .. (U .. (R .. (VO .. V))), 0));
																return nil, k, g, v, a, x;
															end;
															return 29894, k, g, v, a, x;
														end;
													end;
												else
													if A > 23914.5 then
														if A > 29918.5 then
															if A == 29943 then
																a = RV(R) or 1;
																return 33185, k, g, v, a, x;
															end;
														else
															if A == 29894 then
																f = e(RR(V, a));
																return nil, k, g, v, a, x;
															end;
														end;
													else
														if A == 17935 then
															if v > 0 then
																f = e(RR(V, a));
																return nil, k, g, v, a, x;
															end;
															return 87499, k, g, v, a, x;
														end;
													end;
												end;
											else
												if A > 49086 then
													if A > 54962 then
														if A > 73187.5 then
															if A == 87499 then
																x = RD(k, a);
																return 8765, k, g, v, a, x;
															end;
														else
															if A == 58876 then
																g = RD(k, 1);
																return 47124, k, g, v, a, x;
															end;
														end;
													else
														if A == 51048 then
															if Zq(V) ~= b then
																f = e(RR(V, R));
																return nil, k, g, v, a, x;
															end;
															return 6036, k, g, v, a, x;
														end;
													end;
												else
													if A > 40154.5 then
														if A == 47124 then
															v = g and g[5] or 0;
															return 29943, k, g, v, a, x;
														end;
													else
														if A == 33185 then
															if a == 0 then
																f = e(RR(V, 0));
																return nil, k, g, v, a, x;
															end;
															return 17935, k, g, v, a, x;
														end;
													end;
												end;
											end;
										end;
										local p = 51048;
										while p do
											p, A, k, g, v, a = j(p, A, k, g, v, a);
										end;
										if f then
											return x(f, 1, f.n);
										end;
									end;
									local function Rh(...)
										local V;
										local R;
										local A;
										local k;
										local g;
										local v;
										local a;
										local f = BL.unpack or Pe;
										local function x(...)
											return { n = q("#", ...), ... };
										end;
										local function e(V, R, A, k, g, v, f, ...)
											if V < 71402 then
												if 37224.5 > V then
													if V < 32967.5 then
														if V == 32950 then
															k = Rn();
															return 95461, R, A, k, g, v, f, ...;
														end;
													else
														if V == 32985 then
															if A then
																a = x(...);
																return nil, R, A, k, g, v, f, ...;
															end;
															return 32950, R, A, k, g, v, f, ...;
														end;
													end;
												else
													if V > 47833 then
														if V > 58270.5 then
															if V == 62339 then
																A = ...;
																return 32985, R, A, k, g, v, f, ...;
															end;
														else
															if V == 54202 then
																if R == 0 then
																	a = x(RR(VW, 2));
																	return nil, R, A, k, g, v, f, ...;
																end;
																return 62339, R, A, k, g, v, f, ...;
															end;
														end;
													else
														if V == 41464 then
															R = RY(S, ...);
															return 54202, R, A, k, g, v, f, ...;
														end;
													end;
												end;
											else
												if V < 86381 then
													if V > 81841 then
														if V == 83217 then
															v = g and g[4] or 0;
															return 80465, R, A, k, g, v, f, ...;
														end;
													else
														if V == 80465 then
															f = R > 1 and RY(2, ...) or Vf;
															return 89545, R, A, k, g, v, f, ...;
														end;
													end;
												else
													if 89738.5 > V then
														if V == 89545 then
															if Zq(f) == b then
																a = x(RR(((Rt or Va)) .. (U .. (v .. (VO .. f))), 0));
																return nil, R, A, k, g, v, f, ...;
															end;
															return 89932, R, A, k, g, v, f, ...;
														end;
													else
														if V < 92696.5 then
															if V == 89932 then
																a = x(RR(f, 0));
																return nil, R, A, k, g, v, f, ...;
															end;
														else
															if V == 95461 then
																g = RD(k, 1);
																return 83217, R, A, k, g, v, f, ...;
															end;
														end;
													end;
												end;
											end;
										end;
										local j = 41464;
										while j do
											j, V, R, A, k, g, v = e(j, V, R, A, k, g, v, ...);
										end;
										if a then
											return f(a, 1, a.n);
										end;
									end;
									local function Ry(V, ...)
										local R;
										local A;
										local k;
										local g;
										local v;
										local a = BL.unpack or Pe;
										local function f(...)
											return { n = q("#", ...), ... };
										end;
										local function x(R, A, k, g, a, ...)
											if 68102 > R then
												if R > 44390 then
													if 59940.5 > R then
														if R == 58375 then
															g = A[F];
															return 92878, A, k, g, a, ...;
														end;
													else
														if R == 61506 then
															v = f(Vu(a, 1, a[-15125997]));
															return nil, A, k, g, a, ...;
														end;
													end;
												else
													if R == 30405 then
														A = Rn();
														return 74698, A, k, g, a, ...;
													end;
												end;
											else
												if R > 80657.5 then
													if 89747.5 > R then
														if R == 86617 then
															if not a[1] then
																for V = k + 1, A[C], 1 do
																	A[V] = nil;
																end;
																A[C] = k;
																A[F] = g;
															end;
															return 61506, A, k, g, a, ...;
														end;
													else
														if R == 92878 then
															a = RJ(Rk(V, ...));
															return 86617, A, k, g, a, ...;
														end;
													end;
												else
													if R == 74698 then
														k = A[C];
														return 58375, A, k, g, a, ...;
													end;
												end;
											end;
										end;
										local e = 30405;
										while e do
											e, R, A, k, g = x(e, R, A, k, g, ...);
										end;
										if v then
											return a(v, 1, v.n);
										end;
									end;
									local function RL(V, R, ...)
										local A;
										local k;
										local g;
										local v;
										local a;
										local f = BL.unpack or Pe;
										local function x(...)
											return { n = q("#", ...), ... };
										end;
										local function e(A, k, g, v, f, ...)
											if A < 84401 then
												if A < 56542.5 then
													if A == 44102 then
														g = k[C];
														return 90788, k, g, v, f, ...;
													end;
												else
													if A < 75269 then
														if A == 68983 then
															a = x(Vu(f, 1, f[-15125997]));
															return nil, k, g, v, f, ...;
														end;
													else
														if A == 81555 then
															if not f[1] then
																for V = g + 1, k[C], 1 do
																	k[V] = nil;
																end;
																k[C] = g;
																k[F] = v;
															end;
															return 68983, k, g, v, f, ...;
														end;
													end;
												end;
											else
												if 89017.5 > A then
													if A == 87247 then
														f = RJ(RH(V, R, ...));
														return 81555, k, g, v, f, ...;
													end;
												else
													if A < 93033.5 then
														if A == 90788 then
															v = k[F];
															return 87247, k, g, v, f, ...;
														end;
													else
														if A == 95279 then
															k = Rn();
															return 44102, k, g, v, f, ...;
														end;
													end;
												end;
											end;
										end;
										local j = 95279;
										while j do
											j, A, k, g, v = e(j, A, k, g, v, ...);
										end;
										if a then
											return f(a, 1, a.n);
										end;
									end;
									local function RP(V)
										local R;
										local A;
										local k = BL.unpack or Pe;
										local function g(...)
											return { n = q("#", ...), ... };
										end;
										local function v(R, k)
											if R > 50470.5 then
												if R > 66669.5 then
													if R == 78643 then
														for R = 1, #V, 1 do
															local A = V:sub(R, R);
															if not W[VG](Vx, A, 1, true) then
																RR(Ve, 2);
															end;
															if k[A] then
																RR(VJ, 2);
															end;
															k[A] = true;
														end;
														return nil, k;
													end;
												else
													if R == 54696 then
														k = {};
														return 78643, k;
													end;
												end;
											else
												if R == 46245 then
													if Zq(V) ~= b then
														A = g();
														return nil, k;
													end;
													return 54696, k;
												end;
											end;
										end;
										local a = 46245;
										while a do
											a, R = v(a, R);
										end;
										if A then
											return k(A, 1, A.n);
										end;
									end;
									local function RC(V, R, A)
										local k;
										local g;
										local v;
										local a;
										local f;
										local x;
										local e;
										local j;
										local p = BL.unpack or Pe;
										local function o(...)
											return { n = q("#", ...), ... };
										end;
										local function c(k, g, v, a, f, x, e, p)
											if k < 57007 then
												if k < 34927.5 then
													if k < 9554 then
														if k == 4982 then
															if Zq(V) == VH then
																local R = RD(v, 1);
																local A = R and R[5] or 0;
																if A > 0 then
																	if V <= A then
																		j = o(Rx(V + 1, g));
																		return nil, g, v, a, f, x, e, p;
																	end;
																	V = V - A;
																end;
															end;
															return 55804, g, v, a, f, x, e, p;
														end;
													else
														if 21812 > k then
															if k == 14126 then
																p = #g;
																return 47784, g, v, a, f, x, e, p;
															end;
														else
															if k == 29498 then
																g = R;
																return 58210, g, v, a, f, x, e, p;
															end;
														end;
													end;
												else
													if k > 50972.5 then
														if k < 54982.5 then
															if k == 54161 then
																j = o(Vu(e, 1, p));
																return nil, g, v, a, f, x, e, p;
															end;
														else
															if k == 55804 then
																if Zq(V) == VH then
																	if V == 0 then
																		if Zq(g) ~= b then
																			j = o(Rx(V, g));
																			return nil, g, v, a, f, x, e, p;
																		end;
																		local R = {};
																		for V = 1, #g, 1 do
																			local A = g:sub(V, V);
																			if A == C then
																				R[V] = D;
																			elseif A == B then
																				R[V] = VN;
																			elseif A == Vp then
																				R[V] = -1;
																			elseif A == VX then
																				R[V] = RC;
																			elseif A == Vo then
																				R[V] = 0;
																			else
																				R[V] = nil;
																			end;
																		end;
																		j = o(Vu(R, 1, #g));
																		return nil, g, v, a, f, x, e, p;
																	end;
																	a = RD(v, V);
																	if not a then
																		if v[C] > 0 and Zq(g) == b then
																			local V = {};
																			local R = #g;
																			if g:find(Vo) then
																				R = R + 1;
																			end;
																			j = o(Vu(V, 1, R));
																			return nil, g, v, a, f, x, e, p;
																		end;
																		j = o(Rx(V + 1, g));
																		return nil, g, v, a, f, x, e, p;
																	end;
																	f = a[2];
																else
																	if not Rj[V] then
																		j = o(Rx(V, g));
																		return nil, g, v, a, f, x, e, p;
																	end;
																	f = V;
																	a = { [2] = V, [3] = Rj[V] };
																end;
																return 40357, g, v, a, f, x, e, p;
															end;
														end;
													else
														if k > 44070.5 then
															if k == 47784 then
																if g:find(Vo) then
																	p = p + 1;
																end;
																return 54161, g, v, a, f, x, e, p;
															end;
														else
															if k == 40357 then
																if Zq(g) ~= b then
																	j = o(Rx(V, g));
																	return nil, g, v, a, f, x, e, p;
																end;
																return 73516, g, v, a, f, x, e, p;
															end;
														end;
													end;
												end;
											else
												if k > 71882.5 then
													if k > 84259.5 then
														if 92967 > k then
															if k == 88002 then
																RP(g);
																return 97932, g, v, a, f, x, e, p;
															end;
														else
															if k == 97932 then
																v = Rn();
																return 4982, g, v, a, f, x, e, p;
															end;
														end;
													else
														if k < 77016.5 then
															if k == 73516 then
																x = a and a[3];
																return 80517, g, v, a, f, x, e, p;
															end;
														else
															if k == 80517 then
																e = {};
																return 64198, g, v, a, f, x, e, p;
															end;
														end;
													end;
												else
													if k > 61204 then
														if 67223.5 > k then
															if k == 64198 then
																for V = 1, #g, 1 do
																	local R = g:sub(V, V);
																	if R == C then
																		e[V] = x and x[11953363] or K;
																	elseif R == B then
																		e[V] = Rt;
																	elseif R == Vp then
																		e[V] = (a and a[4]) or (x and x[9653459]) or -1;
																	elseif R == VX then
																		e[V] = f;
																	elseif R == Vo then
																		e[V] = x and #((x[14467841] or {})) or 0;
																		e[V + 1] = x and x[2740438] or false;
																	else
																		e[V] = nil;
																	end;
																end;
																return 14126, g, v, a, f, x, e, p;
															end;
														else
															if k == 70249 then
																if Zq(V) == Vj then
																	local k = Rc[V];
																	if not k or k[C] == 0 then
																		j = o(Rx(V, R, A));
																		return nil, g, v, a, f, x, e, p;
																	end;
																	local c = RV(R) or 0;
																	local t;
																	if c == 0 then
																		t = k[k[C]];
																	else
																		t = k[(k[C] - c) + 1];
																	end;
																	local r = A;
																	if Zq(r) ~= b then
																		j = o(Rx(V, R, A));
																		return nil, g, v, a, f, x, e, p;
																	end;
																	RP(r);
																	if not t then
																		if Zq(r) ~= b then
																			j = o(nil);
																			return nil, g, v, a, f, x, e, p;
																		end;
																		local V = {};
																		j = o(Vu(V, 1, #r));
																		return nil, g, v, a, f, x, e, p;
																	end;
																	local l = t[3];
																	local n = {};
																	for V = 1, #r, 1 do
																		local R = r:sub(V, V);
																		if R == C then
																			n[V] = l and l[11953363] or K;
																		elseif R == B then
																			n[V] = Rt;
																		elseif R == Vp then
																			n[V] = t[4] or (l and l[9653459]) or -1;
																		elseif R == VX then
																			n[V] = t[2];
																		elseif R == Vo then
																			n[V] = l and #((l[14467841] or {})) or 0;
																			n[V + 1] = l and l[2740438] or false;
																		else
																			n[V] = nil;
																		end;
																	end;
																	local D = #r;
																	if r:find(Vo) then
																		D = D + 1;
																	end;
																	j = o(Vu(n, 1, D));
																	return nil, g, v, a, f, x, e, p;
																end;
																return 29498, g, v, a, f, x, e, p;
															end;
														end;
													else
														if k == 58210 then
															if Zq(V) == VH and V < 0 then
																RR(Vc, 2);
															end;
															return 88002, g, v, a, f, x, e, p;
														end;
													end;
												end;
											end;
										end;
										local t = 70249;
										while t do
											t, k, g, v, a, f, x, e = c(t, k, g, v, a, f, x, e);
										end;
										if j then
											return p(j, 1, j.n);
										end;
									end;
									local function Rq(...)
										local V;
										local R;
										local A, k, g;
										local v;
										local a;
										local f;
										local x = BL.unpack or Pe;
										local function e(...)
											return { n = q("#", ...), ... };
										end;
										local function j(V, R, A, k, g, v, a, x, ...)
											if V > 41177 then
												if 47851.5 > V then
													if V > 45062.5 then
														if V == 45501 then
															A = R[1];
															return 44624, R, A, k, g, v, a, x, ...;
														end;
													else
														if V == 44624 then
															if Zq(A) == Vj then
																k = Rc[A] or { [C] = 0 };
																v = R[2];
																g = RV(R[3]) or 0;
															else
																k = Rn();
																v = A;
																g = RV(R[2]) or 1;
															end;
															return 4338, R, A, k, g, v, a, x, ...;
														end;
													end;
												else
													if V > 57709 then
														if 71723 > V then
															if V == 65216 then
																if v ~= nil or Zq(R[1]) ~= Vj then
																	x = x + 1;
																end;
																return 36734, R, A, k, g, v, a, x, ...;
															end;
														else
															if V == 78230 then
																f = e(BL[Vr](a, Vl) .. Vl);
																return nil, R, A, k, g, v, a, x, ...;
															end;
														end;
													else
														if V == 50202 then
															R = RJ(...);
															return 45501, R, A, k, g, v, a, x, ...;
														end;
													end;
												end;
											else
												if V < 26927.5 then
													if 10729.5 > V then
														if V == 4338 then
															a = {};
															return 37730, R, A, k, g, v, a, x, ...;
														end;
													else
														if V == 17121 then
															x = k[C] - g;
															return 65216, R, A, k, g, v, a, x, ...;
														end;
													end;
												else
													if V > 37232 then
														if V == 37730 then
															if v ~= nil then
																a[#a + 1] = Rv(v);
															end;
															return 17121, R, A, k, g, v, a, x, ...;
														end;
													else
														if V == 36734 then
															for V = x, 1, -1 do
																local R = k[V];
																if R then
																	local V = R[3];
																	local A = V and V[11953363] or K;
																	local k = R[4] or (V and V[9653459]) or 0;
																	local g = ((Rt or Va)) .. (U .. k);
																	if A ~= K then
																		g = g .. (Vt .. A);
																	end;
																	a[#a + 1] = g;
																end;
															end;
															return 78230, R, A, k, g, v, a, x, ...;
														end;
													end;
												end;
											end;
										end;
										local p = 50202;
										while p do
											p, V, R, A, k, g, v, a = j(p, V, R, A, k, g, v, a, ...);
										end;
										if f then
											return x(f, 1, f.n);
										end;
									end;
									local RF;
									local RM;
									local function RB(V, R, A, k, g, v, a)
										local f, x;
										local e;
										local j, p, o, c, t, l, n, D, s;
										local S;
										local y = 1;
										while true do
											if y <= 2 then
												if y <= 1 then
													if y == 1 then
														f, x = V[3898373], V[10670481];
														y = 2;
													end;
												else
													if y == 2 then
														e = 1;
														y = 3;
													end;
												end;
											else
												if y <= 3 then
													if y == 3 then
														S = A[4];
														y = 4;
													end;
												else
													if y == 4 then
														while true do
															j = f[e];
															e = e + 1;
															p = j[1];
															local y = j[4875535];
															if y and y ~= S then
																S = y;
																A[4] = y;
																Rr[z] = y;
															end;
															o = j[5];
															if p < 0 then
																p = -p;
																D = p % 65;
																n = ((p - D)) / 65;
																p = D;
																if n ~= S then
																	S = n;
																	A[4] = n;
																	Rr[z] = n;
																end;
															end;
															if p <= 34 then
																if p <= 11 then
																	if p <= 5 then
																		if p <= 2 then
																			if p <= 1 then
																				if p == 1 then
																					c = j[2];
																					A[1] = nil;
																					A[2] = nil;
																					A[3] = nil;
																					v[C] = a;
																					return k[o], k[c];
																				else
																					Rl(p);
																				end;
																			else
																				if p == 2 then
																					c = j[2];
																					t = j[3];
																					k[o] = k[c] ^ k[t];
																				else
																					Rl(p);
																				end;
																			end;
																		else
																			if p <= 3 then
																				if p == 3 then
																					c = j[2];
																					t = j[3];
																					k[o] = k[c] + k[t];
																				else
																					Rl(p);
																				end;
																			else
																				if p <= 4 then
																					if p == 4 then
																						c = j[2];
																						k[o] = not k[c];
																					else
																						Rl(p);
																					end;
																				else
																					if p == 5 then
																						c = j[2];
																						t = j[3];
																						k[o] = k[c] > k[t];
																					else
																						Rl(p);
																					end;
																				end;
																			end;
																		end;
																	else
																		if p <= 6 then
																			if p == 6 then
																				c = j[2];
																				k[o] = x[c];
																			else
																				Rl(p);
																			end;
																		else
																			if p <= 10 then
																				if p <= 8 then
																					if p <= 7 then
																						if p == 7 then
																							k[o] = RF[r];
																						else
																							Rl(p);
																						end;
																					else
																						if p == 8 then
																							c = j[2];
																							t = j[3];
																							k[o] = k[c] .. k[t];
																						else
																							Rl(p);
																						end;
																					end;
																				else
																					if p <= 9 then
																						if p == 9 then
																							c = j[2];
																							t = j[3];
																							n = RV(k[o]);
																							if n == nil then
																								RR(VP .. (Zq(k[o]) .. VC), 0);
																							end;
																							k[o] = n;
																							n = RV(k[c]);
																							if n == nil then
																								RR(Vq .. (Zq(k[c]) .. VC), 0);
																							end;
																							k[c] = n;
																							n = RV(k[t]);
																							if n == nil then
																								RR(VF .. (Zq(k[t]) .. VC), 0);
																							end;
																							k[t] = n;
																						else
																							Rl(p);
																						end;
																					else
																						if p == 10 then
																							c = j[2];
																							t = j[3];
																							k[o] = k[c] - k[t];
																						else
																							Rl(p);
																						end;
																					end;
																				end;
																			else
																				if p == 11 then
																					k[o] = nil;
																				else
																					Rl(p);
																				end;
																			end;
																		end;
																	end;
																else
																	if p <= 12 then
																		if p == 12 then
																			c = j[2];
																			k[o] = k[c];
																		else
																			Rl(p);
																		end;
																	else
																		if p <= 25 then
																			if p <= 18 then
																				if p <= 17 then
																					if p <= 14 then
																						if p <= 13 then
																							if p == 13 then
																								c = j[2];
																								t = j[3];
																								l = j[4];
																								n = k[c];
																								if o ~= 0 then
																									k[o] = nil;
																								end;
																								if VU and (n == VU and ((k[t[1]] == nil or k[t[1]] == 1))) then
																									if not A[1] then
																										A[1] = VU(A[2]);
																									end;
																									if l == -1 then
																										k[o] = { [-15125997] = 1, A[1] };
																									elseif l == 2 then
																										k[o], k[o + 1] = A[1], nil;
																									elseif l == 1 then
																										k[o] = A[1];
																									end;
																								else
																									local V = Rj[n];
																									local R = V == nil and not Rp[n];
																									if R then
																										A[5] = ((A[5] or 0)) + 1;
																									end;
																									if l == -1 then
																										k[o] = RJ(n(k[t[1]], k[t[2]]));
																									elseif l == 2 then
																										k[o], k[o + 1] = n(k[t[1]], k[t[2]]);
																									elseif l == 1 then
																										k[o] = n(k[t[1]], k[t[2]]);
																									else
																										n(k[t[1]], k[t[2]]);
																									end;
																									if R then
																										A[5] = A[5] - 1;
																									end;
																								end;
																							else
																								Rl(p);
																							end;
																						else
																							if p == 14 then
																								c = j[2];
																								t = j[3];
																								l = j[4];
																								if k[l] ~= k[l] then
																									k[o] = false;
																								elseif k[l] > 0 then
																									k[o] = k[c] <= k[t];
																								else
																									k[o] = k[c] >= k[t];
																								end;
																							else
																								Rl(p);
																							end;
																						end;
																					else
																						if p <= 15 then
																							if p == 15 then
																								A[1] = nil;
																								A[2] = nil;
																								A[3] = nil;
																								v[C] = a;
																								return;
																							else
																								Rl(p);
																							end;
																						else
																							if p <= 16 then
																								if p == 16 then
																									c = j[2];
																									if VU and not A[1] then
																										A[1] = VU(A[2]);
																									end;
																									n = A[1][x[c]];
																									if n == VU then
																										n = RF[Vn];
																									elseif n == VE then
																										n = RF[VD];
																									elseif n == RW then
																										n = RF[Vw];
																									elseif n == RO then
																										n = RF[VQ];
																									elseif n == Rk then
																										n = RF[VS];
																									elseif n == RH then
																										n = RF[Vh];
																									elseif n == RR then
																										n = RF[Vy];
																									elseif n == Rg then
																										n = RF[VL];
																									end;
																									k[o] = n;
																								else
																									Rl(p);
																								end;
																							else
																								if p == 17 then
																									c = j[2];
																									t = j[3];
																									k[o] = k[c][t];
																								else
																									Rl(p);
																								end;
																							end;
																						end;
																					end;
																				else
																					if p == 18 then
																						c = j[2];
																						t = j[3];
																						k[o] = k[c] == k[t];
																					else
																						Rl(p);
																					end;
																				end;
																			else
																				if p <= 22 then
																					if p <= 21 then
																						if p <= 19 then
																							if p == 19 then
																								c = j[2];
																								t = j[3];
																								if Zq(t) == VM then
																									for V = 1, #t, 1 do
																										k[o][(c + V) - 1] = k[t[V]];
																									end;
																								else
																									n = k[t];
																									for V = 1, n[-15125997], 1 do
																										k[o][(c + V) - 1] = n[V];
																									end;
																								end;
																							else
																								Rl(p);
																							end;
																						else
																							if p <= 20 then
																								if p == 20 then
																									c = j[2];
																									R[o][1] = k[c];
																								else
																									Rl(p);
																								end;
																							else
																								if p == 21 then
																									c = j[2];
																									l = j[4];
																									n = k[c];
																									if o ~= 0 then
																										k[o] = nil;
																									end;
																									if VU and n == VU then
																										if not A[1] then
																											A[1] = VU(A[2]);
																										end;
																										if l == -1 then
																											k[o] = { [-15125997] = 1, A[1] };
																										elseif l == 2 then
																											k[o], k[o + 1] = A[1], nil;
																										elseif l == 1 then
																											k[o] = A[1];
																										end;
																									else
																										local V = Rj[n];
																										local R = V == nil and not Rp[n];
																										if R then
																											A[5] = ((A[5] or 0)) + 1;
																										end;
																										if l == -1 then
																											k[o] = RJ(n());
																										elseif l == 2 then
																											k[o], k[o + 1] = n();
																										elseif l == 1 then
																											k[o] = n();
																										else
																											n();
																										end;
																										if R then
																											A[5] = A[5] - 1;
																										end;
																									end;
																								else
																									Rl(p);
																								end;
																							end;
																						end;
																					else
																						if p == 22 then
																							c = j[2];
																							t = j[3];
																							l = j[4];
																							n = k[c];
																							if o ~= 0 then
																								k[o] = nil;
																							end;
																							if VU and (n == VU and ((k[t[1]] == nil or k[t[1]] == 1))) then
																								if not A[1] then
																									A[1] = VU(A[2]);
																								end;
																								if l == -1 then
																									k[o] = { [-15125997] = 1, A[1] };
																								elseif l == 2 then
																									k[o], k[o + 1] = A[1], nil;
																								elseif l == 1 then
																									k[o] = A[1];
																								end;
																							else
																								local V = Rj[n];
																								local R = V == nil and not Rp[n];
																								if R then
																									A[5] = ((A[5] or 0)) + 1;
																								end;
																								if l == -1 then
																									k[o] = RJ(n(k[t[1]]));
																								elseif l == 2 then
																									k[o], k[o + 1] = n(k[t[1]]);
																								elseif l == 1 then
																									k[o] = n(k[t[1]]);
																								else
																									n(k[t[1]]);
																								end;
																								if R then
																									A[5] = A[5] - 1;
																								end;
																							end;
																						else
																							Rl(p);
																						end;
																					end;
																				else
																					if p <= 24 then
																						if p <= 23 then
																							if p == 23 then
																								c = j[2];
																								if VU and not A[1] then
																									A[1] = VU(A[2]);
																								end;
																								A[1][x[o]] = k[c];
																							else
																								Rl(p);
																							end;
																						else
																							if p == 24 then
																								c = j[2];
																								t = j[3];
																								k[o] = k[c] * k[t];
																							else
																								Rl(p);
																							end;
																						end;
																					else
																						if p == 25 then
																							k[o] = nil;
																							k[o] = {};
																						else
																							Rl(p);
																						end;
																					end;
																				end;
																			end;
																		else
																			if p <= 30 then
																				if p <= 26 then
																					if p == 26 then
																						c = j[2];
																						t = j[3];
																						k[o][k[c]] = k[t];
																					else
																						Rl(p);
																					end;
																				else
																					if p <= 28 then
																						if p <= 27 then
																							if p == 27 then
																								c = j[2];
																								k[o] = -k[c];
																							else
																								Rl(p);
																							end;
																						else
																							if p == 28 then
																								c = j[2];
																								t = j[3];
																								k[o] = k[c] <= k[t];
																							else
																								Rl(p);
																							end;
																						end;
																					else
																						if p <= 29 then
																							if p == 29 then
																								c = j[2];
																								n = ((V[14504425] or {}))[c];
																								local g = n[14136061];
																								D = {};
																								if g then
																									for V = 1, #g, 1 do
																										local A = g[V];
																										if A < 0 then
																											D[V] = R[-A];
																										else
																											D[V] = k[A];
																										end;
																									end;
																								end;
																								if VU and not A[1] then
																									A[1] = VU(A[2]);
																								end;
																								k[o] = RM(n, D, A[1]);
																							else
																								Rl(p);
																							end;
																						else
																							if p == 30 then
																								n = k[o];
																								if VU and n == VU then
																									if not A[1] then
																										A[1] = VU(A[2]);
																									end;
																									local V = A[1];
																									A[1] = nil;
																									A[2] = nil;
																									A[3] = nil;
																									v[C] = a;
																									return V;
																								end;
																								if n == A[2] then
																									local R, A = RX(V);
																									k, g = R, A;
																									e = 1;
																								else
																									if Rj[n] == nil and not Rp[n] then
																										A[5] = ((A[5] or 0)) + 1;
																									end;
																									local V = RJ(n());
																									A[1] = nil;
																									A[2] = nil;
																									A[3] = nil;
																									v[C] = a;
																									return Vu(V, 1, V[-15125997]);
																								end;
																							else
																								Rl(p);
																							end;
																						end;
																					end;
																				end;
																			else
																				if p <= 31 then
																					if p == 31 then
																						k[o] = nil;
																					else
																						Rl(p);
																					end;
																				else
																					if p <= 32 then
																						if p == 32 then
																							c = j[2];
																							n = k[c];
																							k[o] = nil;
																							k[o] = { n };
																						else
																							Rl(p);
																						end;
																					else
																						if p <= 33 then
																							if p == 33 then
																								c = j[2];
																								k[o] = k[c][1];
																							else
																								Rl(p);
																							end;
																						else
																							if p == 34 then
																								c = j[2];
																								t = j[3];
																								l = j[4];
																								k[o] = k[c] + k[t];
																								k[o] = k[o] - k[l];
																							else
																								Rl(p);
																							end;
																						end;
																					end;
																				end;
																			end;
																		end;
																	end;
																end;
															else
																if p <= 41 then
																	if p <= 35 then
																		if p == 35 then
																			e = o;
																		else
																			Rl(p);
																		end;
																	else
																		if p <= 40 then
																			if p <= 37 then
																				if p <= 36 then
																					if p == 36 then
																						n = k[o];
																						D = Zq(n);
																						if D == VH or D == b or D == VB then
																							RR(VI .. (D .. Vz), 2);
																						end;
																					else
																						Rl(p);
																					end;
																				else
																					if p == 37 then
																						c = j[2];
																						n = k[o];
																						k[o] = nil;
																						if n then
																							e = c;
																						end;
																					else
																						Rl(p);
																					end;
																				end;
																			else
																				if p <= 38 then
																					if p == 38 then
																						c = j[2];
																						t = j[3];
																						k[o] = nil;
																					else
																						Rl(p);
																					end;
																				else
																					if p <= 39 then
																						if p == 39 then
																							c = j[2];
																							t = j[3];
																							l = j[4];
																							if t == 0 then
																								n = k[o] + 1;
																								k[o] = n;
																								if n <= k[c] then
																									e = l;
																								end;
																							else
																								n = k[o] + k[t];
																								k[o] = n;
																								if n ~= n then
 
																								elseif k[t] ~= k[t] then
 
																								elseif k[t] > 0 then
																									if n <= k[c] then
																										e = l;
																									end;
																								else
																									if n >= k[c] then
																										e = l;
																									end;
																								end;
																							end;
																						else
																							Rl(p);
																						end;
																					else
																						if p == 40 then
																							c = j[2];
																							t = j[3];
																							n = { [-15125997] = 0 };
																							for V, R in RA(c) do
																								n[-15125997] = n[-15125997] + 1;
																								n[n[-15125997]] = k[R];
																							end;
																							if t ~= 0 then
																								D = k[t];
																								for V = 1, D[-15125997], 1 do
																									n[-15125997] = n[-15125997] + 1;
																									n[n[-15125997]] = D[V];
																								end;
																							end;
																							k[o] = n;
																						else
																							Rl(p);
																						end;
																					end;
																				end;
																			end;
																		else
																			if p == 41 then
																				c = j[2];
																				n = k[o];
																				k[o] = nil;
																				if not n then
																					e = c;
																				end;
																			else
																				Rl(p);
																			end;
																		end;
																	end;
																else
																	if p <= 55 then
																		if p <= 46 then
																			if p <= 44 then
																				if p <= 43 then
																					if p <= 42 then
																						if p == 42 then
																							c = j[2];
																							if VU and not A[1] then
																								A[1] = VU(A[2]);
																							end;
																							k[o] = nil;
																							k[o] = A[1][x[c]];
																						else
																							Rl(p);
																						end;
																					else
																						if p == 43 then
																							c = j[2];
																							n, D = k[o], k[c];
																							if VU and (n == VU and ((D[-15125997] == 0 or D[1] == nil or D[1] == 1))) then
																								if not A[1] then
																									A[1] = VU(A[2]);
																								end;
																								local V = A[1];
																								A[1] = nil;
																								A[2] = nil;
																								A[3] = nil;
																								v[C] = a;
																								return V;
																							end;
																							if n == A[2] then
																								local R, A = RX(V, Vu(D, 1, D[-15125997]));
																								k, g = R, A;
																								e = 1;
																							else
																								if Rj[n] == nil and not Rp[n] then
																									A[5] = ((A[5] or 0)) + 1;
																								end;
																								local V = RJ(n(Vu(D, 1, D[-15125997])));
																								A[1] = nil;
																								A[2] = nil;
																								A[3] = nil;
																								v[C] = a;
																								return Vu(V, 1, V[-15125997]);
																							end;
																						else
																							Rl(p);
																						end;
																					end;
																				else
																					if p == 44 then
																						c = j[2];
																						k[o] = #k[c];
																					else
																						Rl(p);
																					end;
																				end;
																			else
																				if p <= 45 then
																					if p == 45 then
																						A[1] = nil;
																						A[2] = nil;
																						A[3] = nil;
																						v[C] = a;
																						return k[o];
																					else
																						Rl(p);
																					end;
																				else
																					if p == 46 then
																						c = j[2];
																						t = j[3];
																						k[o] = k[c] ~= k[t];
																					else
																						Rl(p);
																					end;
																				end;
																			end;
																		else
																			if p <= 53 then
																				if p <= 48 then
																					if p <= 47 then
																						if p == 47 then
																							c = j[2];
																							t = j[3];
																							A[1] = nil;
																							A[2] = nil;
																							A[3] = nil;
																							v[C] = a;
																							return k[o], k[c], k[t];
																						else
																							Rl(p);
																						end;
																					else
																						if p == 48 then
																							c = j[2];
																							t = j[3];
																							k[o] = k[c] < k[t];
																						else
																							Rl(p);
																						end;
																					end;
																				else
																					if p <= 50 then
																						if p <= 49 then
																							if p == 49 then
																								c = j[2];
																								t = j[3];
																								k[o] = k[c] / k[t];
																							else
																								Rl(p);
																							end;
																						else
																							if p == 50 then
																								c = j[2];
																								t = j[3];
																								l = j[4];
																								n = k[o];
																								D = k[c];
																								s = k[t];
																								local V, R;
																								if Vd and n == Vd then
																									V, R = Vd(D, s);
																								elseif VU and (n == VU and ((D == nil or D == 1))) then
																									if not A[1] then
																										A[1] = VU(A[2]);
																									end;
																									V, R = A[1], nil;
																								else
																									local k = Rj[n];
																									local g = k == nil and not Rp[n];
																									local a;
																									if k ~= nil then
																										a = v[F] or 0;
																										v[F] = a + 2;
																										if v[F] > 1000000 then
																											RR(Vb, 2);
																										end;
																									end;
																									if g then
																										A[5] = ((A[5] or 0)) + 1;
																									end;
																									V, R = n(D, s);
																									if g then
																										A[5] = A[5] - 1;
																									end;
																									if a then
																										v[F] = a;
																									end;
																								end;
																								if V == nil then
																									e = l[1];
																								else
																									k[t] = V;
																									n = l[2];
																									if n < 0 then
																										k[-n] = { V };
																									else
																										k[n] = V;
																									end;
																									n = l[3];
																									if n < 0 then
																										k[-n] = { R };
																									else
																										k[n] = R;
																									end;
																									if l[4] ~= 0 then
																										e = l[4];
																									end;
																								end;
																							else
																								Rl(p);
																							end;
																						end;
																					else
																						if p <= 51 then
																							if p == 51 then
																								c = j[2];
																								t = j[3];
																								l = j[4];
																								n = k[c];
																								if o ~= 0 then
																									k[o] = nil;
																								end;
																								if VU and (n == VU and ((k[t[1]] == nil or k[t[1]] == 1))) then
																									if not A[1] then
																										A[1] = VU(A[2]);
																									end;
																									if l == -1 then
																										k[o] = { [-15125997] = 1, A[1] };
																									elseif l == 2 then
																										k[o], k[o + 1] = A[1], nil;
																									elseif l == 1 then
																										k[o] = A[1];
																									end;
																								else
																									local V = Rj[n];
																									local R = V == nil and not Rp[n];
																									if R then
																										A[5] = ((A[5] or 0)) + 1;
																									end;
																									if l == -1 then
																										k[o] = RJ(n(k[t[1]], k[t[2]], k[t[3]]));
																									elseif l == 2 then
																										k[o], k[o + 1] = n(k[t[1]], k[t[2]], k[t[3]]);
																									elseif l == 1 then
																										k[o] = n(k[t[1]], k[t[2]], k[t[3]]);
																									else
																										n(k[t[1]], k[t[2]], k[t[3]]);
																									end;
																									if R then
																										A[5] = A[5] - 1;
																									end;
																								end;
																							else
																								Rl(p);
																							end;
																						else
																							if p <= 52 then
																								if p == 52 then
																									c = j[2];
																									t = j[3];
																									k[o] = k[c] % k[t];
																								else
																									Rl(p);
																								end;
																							else
																								if p == 53 then
																									c = j[2];
																									k[o] = R[c][1];
																								else
																									Rl(p);
																								end;
																							end;
																						end;
																					end;
																				end;
																			else
																				if p <= 54 then
																					if p == 54 then
																						for V = 1, #o, 1 do
																							k[o[V]] = nil;
																						end;
																					else
																						Rl(p);
																					end;
																				else
																					if p == 55 then
																						c = j[2];
																						n = k[o];
																						if VU and (n == VU and ((k[c[1]] == nil or k[c[1]] == 1))) then
																							if not A[1] then
																								A[1] = VU(A[2]);
																							end;
																							local V = A[1];
																							A[1] = nil;
																							A[2] = nil;
																							A[3] = nil;
																							v[C] = a;
																							return V;
																						end;
																						if n == A[2] then
																							local R, A = RX(V, k[c[1]], k[c[2]]);
																							k, g = R, A;
																							e = 1;
																						else
																							if Rj[n] == nil and not Rp[n] then
																								A[5] = ((A[5] or 0)) + 1;
																							end;
																							local V = RJ(n(k[c[1]], k[c[2]]));
																							A[1] = nil;
																							A[2] = nil;
																							A[3] = nil;
																							v[C] = a;
																							return Vu(V, 1, V[-15125997]);
																						end;
																					else
																						Rl(p);
																					end;
																				end;
																			end;
																		end;
																	else
																		if p <= 56 then
																			if p == 56 then
																				c = j[2];
																				t = j[3];
																				if o ~= c and o ~= t then
																					k[o] = nil;
																				end;
																				k[o] = k[c][k[t]];
																			else
																				Rl(p);
																			end;
																		else
																			if p <= 61 then
																				if p <= 58 then
																					if p <= 57 then
																						if p == 57 then
																							n = k[o];
																							A[1] = nil;
																							A[2] = nil;
																							A[3] = nil;
																							v[C] = a;
																							return Vu(n, 1, n[-15125997]);
																						else
																							Rl(p);
																						end;
																					else
																						if p == 58 then
																							c = j[2];
																							n = k[o];
																							if VU and (n == VU and ((k[c[1]] == nil or k[c[1]] == 1))) then
																								if not A[1] then
																									A[1] = VU(A[2]);
																								end;
																								local V = A[1];
																								A[1] = nil;
																								A[2] = nil;
																								A[3] = nil;
																								v[C] = a;
																								return V;
																							end;
																							if n == A[2] then
																								local R, A = RX(V, k[c[1]]);
																								k, g = R, A;
																								e = 1;
																							else
																								if Rj[n] == nil and not Rp[n] then
																									A[5] = ((A[5] or 0)) + 1;
																								end;
																								local V = RJ(n(k[c[1]]));
																								A[1] = nil;
																								A[2] = nil;
																								A[3] = nil;
																								v[C] = a;
																								return Vu(V, 1, V[-15125997]);
																							end;
																						else
																							Rl(p);
																						end;
																					end;
																				else
																					if p <= 59 then
																						if p == 59 then
																							c = j[2];
																							t = j[3];
																							n = k[o];
																							if n == nil then
																								D = k[c];
																								s = k[t];
																								if Zq(D) == VM or Zq(D) == b or Zq(D) == Vi then
																									RR(VZ .. (s .. (VK .. Zq(D))), 2);
																								end;
																							end;
																						else
																							Rl(p);
																						end;
																					else
																						if p <= 60 then
																							if p == 60 then
																								c = j[2];
																								t = j[3];
																								l = j[4];
																								n, D = k[c], k[t];
																								if o ~= 0 then
																									k[o] = nil;
																								end;
																								if VU and (n == VU and ((D[-15125997] == 0 or D[1] == nil or D[1] == 1))) then
																									if not A[1] then
																										A[1] = VU(A[2]);
																									end;
																									if l == -1 then
																										k[o] = { [-15125997] = 1, A[1] };
																									elseif l == 1 then
																										k[o] = A[1];
																									end;
																								else
																									local V = Rj[n] == nil and not Rp[n];
																									local R, g;
																									if Rj[n] ~= nil then
																										R = v[F] or 0;
																										g = D[-15125997];
																										v[F] = R + g;
																										if v[F] > 1000000 then
																											RR(Vb, 2);
																										end;
																									end;
																									if V then
																										A[5] = ((A[5] or 0)) + 1;
																									end;
																									if l == -1 then
																										k[o] = RJ(n(Vu(D, 1, D[-15125997])));
																									elseif l == 1 then
																										k[o] = n(Vu(D, 1, D[-15125997]));
																									else
																										n(Vu(D, 1, D[-15125997]));
																									end;
																									if V then
																										A[5] = A[5] - 1;
																									end;
																									if R then
																										v[F] = R;
																									end;
																								end;
																							else
																								Rl(p);
																							end;
																						else
																							if p == 61 then
																								c = j[2];
																								n = k[o];
																								if VU and (n == VU and ((k[c[1]] == nil or k[c[1]] == 1))) then
																									if not A[1] then
																										A[1] = VU(A[2]);
																									end;
																									local V = A[1];
																									A[1] = nil;
																									A[2] = nil;
																									A[3] = nil;
																									v[C] = a;
																									return V;
																								end;
																								if n == A[2] then
																									local R, A = RX(V, k[c[1]], k[c[2]], k[c[3]]);
																									k, g = R, A;
																									e = 1;
																								else
																									if Rj[n] == nil and not Rp[n] then
																										A[5] = ((A[5] or 0)) + 1;
																									end;
																									local V = RJ(n(k[c[1]], k[c[2]], k[c[3]]));
																									A[1] = nil;
																									A[2] = nil;
																									A[3] = nil;
																									v[C] = a;
																									return Vu(V, 1, V[-15125997]);
																								end;
																							else
																								Rl(p);
																							end;
																						end;
																					end;
																				end;
																			else
																				if p <= 62 then
																					if p == 62 then
																						c = j[2];
																						t = j[3];
																						k[o] = k[c] >= k[t];
																					else
																						Rl(p);
																					end;
																				else
																					if p <= 63 then
																						if p == 63 then
																							c = j[2];
																							k[o][1] = k[c];
																						else
																							Rl(p);
																						end;
																					else
																						if p == 64 then
																							k[o] = g;
																						else
																							Rl(p);
																						end;
																					end;
																				end;
																			end;
																		end;
																	end;
																end;
															end;
														end;
														y = 0;
													end;
												end;
											end;
											if y == 0 then
												break;
											end;
										end;
									end;
									local RI;
									local Rz;
									local Rb = 1;
									while true do
										if Rb <= 22 then
											if Rb <= 11 then
												if Rb <= 5 then
													if Rb <= 2 then
														if Rb <= 1 then
															if Rb == 1 then
																c = g;
																Rb = 2;
															end;
														else
															if Rb == 2 then
																t, r, l, n, D, s, S, y, P, C, F, B, I, z, b, i, K, U, E, d, VV, VR, VY, VA, Vk, VH, Vg, Vv, Va, VO, VW, Vf, VG, Vx, Ve, VJ, Vj, Vp, VX, Vo, Vc, VN, Vt, Vr, Vl, Vn, VD, Vw, VT, VQ, Vm, Vs, VS, Vh, Vy, VL, VP, VC, Vq, VF, VM, VB, VI, Vz, Vb, Vi, VZ, VK = c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8], c[9], c[10], c[11], c[12], c[13], c[14], c[15], c[16], c[17], c[18], c[19], c[20], c[21], c[22], c[23], c[24], c[25], c[26], c[27], c[28], c[29], c[30], c[31], c[32], c[33], c[34], c[35], c[36], c[37], c[38], c[39], c[40], c[41], c[42], c[43], c[44], c[45], c[46], c[47], c[48], c[49], c[50], c[51], c[52], c[53], c[54], c[55], c[56], c[57], c[58], c[59], c[60], c[61], c[62], c[63], c[64], c[65], c[66], c[67], c[68];
																Rb = 3;
															end;
														end;
													else
														if Rb <= 3 then
															if Rb == 3 then
																VU, VE = R, k;
																Rb = 4;
															end;
														else
															if Rb <= 4 then
																if Rb == 4 then
																	Vu = v or BL[t];
																	Rb = 5;
																end;
															else
																if Rb == 5 then
																	Vd = X;
																	Rb = 6;
																end;
															end;
														end;
													end;
												else
													if Rb <= 8 then
														if Rb <= 6 then
															if Rb == 6 then
																RV, RR = o, a;
																Rb = 7;
															end;
														else
															if Rb <= 7 then
																if Rb == 7 then
																	RY, RA = e, w;
																	Rb = 8;
																end;
															else
																if Rb == 8 then
																	Rk, RH = G, xe;
																	Rb = 9;
																end;
															end;
														end;
													else
														if Rb <= 9 then
															if Rb == 9 then
																Rg = Z;
																Rb = 10;
															end;
														else
															if Rb <= 10 then
																if Rb == 10 then
																	Rv = bL;
																	Rb = 11;
																end;
															else
																if Rb == 11 then
																	Ra = BL and BL[r];
																	Rb = 12;
																end;
															end;
														end;
													end;
												end;
											else
												if Rb <= 16 then
													if Rb <= 13 then
														if Rb <= 12 then
															if Rb == 12 then
																RO = O;
																Rb = 13;
															end;
														else
															if Rb == 13 then
																RW = H or T;
																Rb = 14;
															end;
														end;
													else
														if Rb <= 14 then
															if Rb == 14 then
																Rf = J and J[l];
																Rb = 15;
															end;
														else
															if Rb <= 15 then
																if Rb == 15 then
																	RG = BL[n];
																	Rb = 16;
																end;
															else
																if Rb == 16 then
																	Rx = RO and RO[D];
																	Rb = 17;
																end;
															end;
														end;
													end;
												else
													if Rb <= 19 then
														if Rb <= 17 then
															if Rb == 17 then
																Re = RO and RO[s];
																Rb = 18;
															end;
														else
															if Rb <= 18 then
																if Rb == 18 then
																	Rj = x({}, { [y] = P });
																	Rb = 19;
																end;
															else
																if Rb == 19 then
																	Rp = {};
																	Rb = 20;
																end;
															end;
														end;
													else
														if Rb <= 20 then
															if Rb == 20 then
																Ro = { [C] = 0, [F] = 0 };
																Rb = 21;
															end;
														else
															if Rb <= 21 then
																if Rb == 21 then
																	Rc = x({}, { [y] = P });
																	Rb = 22;
																end;
															else
																if Rb == 22 then
																	RN = VU and VU(1) or A or h;
																	Rb = 23;
																end;
															end;
														end;
													end;
												end;
											end;
										else
											if Rb <= 33 then
												if Rb <= 27 then
													if Rb <= 24 then
														if Rb <= 23 then
															if Rb == 23 then
																Rt = (Rx and Rx(1, B)) or I;
																Rb = 24;
															end;
														else
															if Rb == 24 then
																__Prometheus0x5b_line_state = { [z] = 1 };
																Rb = 25;
															end;
														end;
													else
														if Rb <= 25 then
															if Rb == 25 then
																Rr = __Prometheus0x5b_line_state;
																Rb = 26;
															end;
														else
															if Rb <= 26 then
																if Rb == 26 then
																	__Prometheus0x5b_map_error = function(V)
																			local R;
																			local A;
																			local k = BL.unpack or Pe;
																			local function g(...)
																				return { n = q("#", ...), ... };
																			end;
																			local function v(R, k)
																				if R > 35547 then
																					if 65607.5 > R then
																						if R == 49625 then
																							A = g(Rt .. (U .. (Rr[z] .. (E .. (bL(Rr[d]) .. (VV .. k))))));
																							return nil, k;
																						end;
																					else
																						if R == 81590 then
																							k = V:gsub(i, K, 1);
																							return 21469, k;
																						end;
																					end;
																				else
																					if R < 12293 then
																						if R == 3117 then
																							if Zq(V) ~= b then
																								A = g(V);
																								return nil, k;
																							end;
																							return 81590, k;
																						end;
																					else
																						if R == 21469 then
																							if k == V then
																								A = g(V);
																								return nil, k;
																							end;
																							return 49625, k;
																						end;
																					end;
																				end;
																			end;
																			local a = 3117;
																			while a do
																				a, R = v(a, R);
																			end;
																			if A then
																				return k(A, 1, A.n);
																			end;
																		end;
																	Rb = 27;
																end;
															else
																if Rb == 27 then
																	RF = {
																			[Vn] = RQ,
																			[VD] = Rm,
																			[Vw] = Rs,
																			[VT] = Rs,
																			[VQ] = x({ [D] = RC, [s] = Rq, [Vm] = RC }, { [Vs] = RO }),
																			[VS] = Ry,
																			[Vh] = RL,
																			[Vy] = RS,
																			[VL] = Rh,
																			[r] = RT,
																		};
																	Rb = 28;
																end;
															end;
														end;
													end;
												else
													if Rb <= 30 then
														if Rb <= 28 then
															if Rb == 28 then
																Rp[RF[Vn]] = true;
																Rb = 29;
															end;
														else
															if Rb <= 29 then
																if Rb == 29 then
																	Rp[RF[VD]] = true;
																	Rb = 30;
																end;
															else
																if Rb == 30 then
																	Rp[RF[Vw]] = true;
																	Rb = 31;
																end;
															end;
														end;
													else
														if Rb <= 31 then
															if Rb == 31 then
																Rp[RF[VT]] = true;
																Rb = 32;
															end;
														else
															if Rb <= 32 then
																if Rb == 32 then
																	Rp[RF[VS]] = true;
																	Rb = 33;
																end;
															else
																if Rb == 33 then
																	Rp[RF[Vh]] = true;
																	Rb = 34;
																end;
															end;
														end;
													end;
												end;
											else
												if Rb <= 39 then
													if Rb <= 36 then
														if Rb <= 34 then
															if Rb == 34 then
																Rp[RF[Vy]] = true;
																Rb = 35;
															end;
														else
															if Rb <= 35 then
																if Rb == 35 then
																	Rp[RF[VL]] = true;
																	Rb = 36;
																end;
															else
																if Rb == 36 then
																	Rp[RF[r]] = true;
																	Rb = 37;
																end;
															end;
														end;
													else
														if Rb <= 37 then
															if Rb == 37 then
																Rp[RF[VQ]] = true;
																Rb = 38;
															end;
														else
															if Rb <= 38 then
																if Rb == 38 then
																	Rp[RF[VQ][D]] = true;
																	Rb = 39;
																end;
															else
																if Rb == 39 then
																	Rp[RF[VQ][s]] = true;
																	Rb = 40;
																end;
															end;
														end;
													end;
												else
													if Rb <= 42 then
														if Rb <= 40 then
															if Rb == 40 then
																Rp[RF[VQ][Vm]] = true;
																Rb = 41;
															end;
														else
															if Rb <= 41 then
																if Rb == 41 then
																	RX = function(V, ...)
																			local R;
																			local A;
																			local k;
																			local g;
																			local v;
																			local a = BL.unpack or Pe;
																			local function f(...)
																				return { n = q("#", ...), ... };
																			end;
																			local function x(R, A, k, g, a, ...)
																				if 66206.5 > R then
																					if R < 36484 then
																						if R == 26930 then
																							v = f(g, a);
																							return nil, A, k, g, a, ...;
																						end;
																					else
																						if R == 46038 then
																							k = A and #A or 0;
																							return 95306, A, k, g, a, ...;
																						end;
																					end;
																				else
																					if R < 90840.5 then
																						if R == 86375 then
																							A = V[14467841];
																							return 46038, A, k, g, a, ...;
																						end;
																					else
																						if R == 95306 then
																							if not V[2740438] and k <= 3 then
																								g = RG and RG(V[14437437] or 0) or {};
																								if k == 0 then
																									v = f(g);
																									return nil, A, k, g, a, ...;
																								end;
																								local R, x, e = ...;
																								local j = A[1];
																								if j < 0 then
																									g[-j] = { R };
																								else
																									g[j] = R;
																								end;
																								if k >= 2 then
																									local V = A[2];
																									if V < 0 then
																										g[-V] = { x };
																									else
																										g[V] = x;
																									end;
																								end;
																								if k == 3 then
																									local V = A[3];
																									if V < 0 then
																										g[-V] = { e };
																									else
																										g[V] = e;
																									end;
																								end;
																							else
																								local R = RJ(...);
																								g = RG and RG(V[14437437] or 0) or {};
																								for V = 1, k, 1 do
																									local k = A[V];
																									local v = R[V];
																									if k < 0 then
																										g[-k] = { v };
																									else
																										g[k] = v;
																									end;
																								end;
																								a = { [-15125997] = 0 };
																								if V[2740438] then
																									local V = k + 1;
																									if R[-15125997] > k then
																										a[-15125997] = R[-15125997] - k;
																									end;
																									for A = 1, a[-15125997], 1 do
																										a[A] = R[(V + A) - 1];
																									end;
																								end;
																								R = nil;
																							end;
																							return 26930, A, k, g, a, ...;
																						end;
																					end;
																				end;
																			end;
																			local e = 86375;
																			while e do
																				e, R, A, k, g = x(e, R, A, k, g, ...);
																			end;
																			if v then
																				return a(v, 1, v.n);
																			end;
																		end;
																	Rb = 42;
																end;
															else
																if Rb == 42 then
																	RM = function(V, R, A)
																			local k;
																			local g;
																			local v = BL.unpack or Pe;
																			local function a(...)
																				return { n = q("#", ...), ... };
																			end;
																			local function f(v)
																				if v < 42837.5 then
																					if v == 25968 then
																						g = a(k);
																						return nil;
																					end;
																				else
																					if 78788 > v then
																						if v == 59707 then
																							if VU and VE then
																								k = function(...)
																										local A;
																										local g;
																										local v;
																										local a, f;
																										local x;
																										local e = BL.unpack or Pe;
																										local function j(...)
																											return { n = q("#", ...), ... };
																										end;
																										local function p(A, g, v, a, f, e, ...)
																											if A > 53068 then
																												if A > 64253 then
																													if A < 72736.5 then
																														if A == 67364 then
																															a[5] = nil;
																															return 78350, g, v, a, f, e, ...;
																														end;
																													else
																														if A > 78229.5 then
																															if A == 78350 then
																																g[C] = v + 1;
																																return 54659, g, v, a, f, e, ...;
																															end;
																														else
																															if A == 78109 then
																																x = j(RB(V, R, a, f, e, g, v));
																																return nil, g, v, a, f, e, ...;
																															end;
																														end;
																													end;
																												else
																													if A < 54784.5 then
																														if A == 54659 then
																															f, e = RX(V, ...);
																															return 78109, g, v, a, f, e, ...;
																														end;
																													else
																														if 58026 > A then
																															if A == 54910 then
																																g = Rn();
																																return 61142, g, v, a, f, e, ...;
																															end;
																														else
																															if A == 61142 then
																																v = g[C];
																																return 51477, g, v, a, f, e, ...;
																															end;
																														end;
																													end;
																												end;
																											else
																												if A > 41844 then
																													if A < 42395 then
																														if A == 42229 then
																															a[4] = nil;
																															return 67364, g, v, a, f, e, ...;
																														end;
																													else
																														if A > 47019 then
																															if A == 51477 then
																																a = g[v + 1];
																																return 41459, g, v, a, f, e, ...;
																															end;
																														else
																															if A == 42561 then
																																a[2] = k;
																																return 37377, g, v, a, f, e, ...;
																															end;
																														end;
																													end;
																												else
																													if 36128 > A then
																														if A == 34879 then
																															a[1] = false;
																															return 42561, g, v, a, f, e, ...;
																														end;
																													else
																														if A < 39418 then
																															if A == 37377 then
																																a[3] = V;
																																return 42229, g, v, a, f, e, ...;
																															end;
																														else
																															if A == 41459 then
																																if not a then
																																	a = {};
																																	g[v + 1] = a;
																																end;
																																return 34879, g, v, a, f, e, ...;
																															end;
																														end;
																													end;
																												end;
																											end;
																										end;
																										local o = 54910;
																										while o do
																											o, A, g, v, a, f = p(o, A, g, v, a, f, ...);
																										end;
																										if x then
																											return e(x, 1, x.n);
																										end;
																									end;
																								if A ~= RN then
																									VE(k, A);
																								end;
																							else
																								k = function(...)
																										local g;
																										local v;
																										local a;
																										local f, x;
																										local e;
																										local j = BL.unpack or Pe;
																										local function p(...)
																											return { n = q("#", ...), ... };
																										end;
																										local function o(g, v, a, f, x, j, ...)
																											if 60582.5 > g then
																												if g < 44102.5 then
																													if g > 18365.5 then
																														if g < 33401 then
																															if g == 30331 then
																																a = v[C];
																																return 77859, v, a, f, x, j, ...;
																															end;
																														else
																															if g == 36471 then
																																e = p(RB(V, R, f, x, j, v, a));
																																return nil, v, a, f, x, j, ...;
																															end;
																														end;
																													else
																														if g == 6400 then
																															f[3] = V;
																															return 51734, v, a, f, x, j, ...;
																														end;
																													end;
																												else
																													if g > 52389.5 then
																														if g < 55333.5 then
																															if g == 53045 then
																																if not f then
																																	f = {};
																																	v[a + 1] = f;
																																end;
																																return 78513, v, a, f, x, j, ...;
																															end;
																														else
																															if g == 57622 then
																																x, j = RX(V, ...);
																																return 36471, v, a, f, x, j, ...;
																															end;
																														end;
																													else
																														if g == 51734 then
																															f[4] = nil;
																															return 80464, v, a, f, x, j, ...;
																														end;
																													end;
																												end;
																											else
																												if g > 79488.5 then
																													if g > 84166.5 then
																														if g < 90423.5 then
																															if g == 87869 then
																																f[2] = k;
																																return 6400, v, a, f, x, j, ...;
																															end;
																														else
																															if g == 92978 then
																																v = Rn();
																																return 30331, v, a, f, x, j, ...;
																															end;
																														end;
																													else
																														if g == 80464 then
																															f[5] = nil;
																															return 63543, v, a, f, x, j, ...;
																														end;
																													end;
																												else
																													if g > 70701 then
																														if g > 78186 then
																															if g == 78513 then
																																f[1] = A;
																																return 87869, v, a, f, x, j, ...;
																															end;
																														else
																															if g == 77859 then
																																f = v[a + 1];
																																return 53045, v, a, f, x, j, ...;
																															end;
																														end;
																													else
																														if g == 63543 then
																															v[C] = a + 1;
																															return 57622, v, a, f, x, j, ...;
																														end;
																													end;
																												end;
																											end;
																										end;
																										local c = 92978;
																										while c do
																											c, g, v, a, f, x = o(c, g, v, a, f, x, ...);
																										end;
																										if e then
																											return j(e, 1, e.n);
																										end;
																									end;
																							end;
																							return 97869;
																						end;
																					else
																						if v == 97869 then
																							Rj[k] = V;
																							return 25968;
																						end;
																					end;
																				end;
																			end;
																			local x = 59707;
																			while x do
																				x = f(x);
																			end;
																			if g then
																				return v(g, 1, g.n);
																			end;
																		end;
																	Rb = 43;
																end;
															end;
														end;
													else
														if Rb <= 43 then
															if Rb == 43 then
																RI = VU and VU(1) or A or h;
																Rb = 44;
															end;
														else
															if Rb <= 44 then
																if Rb == 44 then
																	Rz = RM(V[1], {}, RI);
																	Rb = 45;
																end;
															else
																if Rb == 45 then
																	return Rz(...);
																end;
															end;
														end;
													end;
												end;
											end;
										end;
										if Rb == 0 then
											break;
										end;
									end;
								end))(c({
									{
										{ 21, 1, 125 },
										{ 6, 20, k[A(R(-0XdaC3), 4394237615342)] },
										{ 7, 1, 18 },
										{ 0x14, 0X1, 0X10 },
										{
											0X18,
											5,
											0x8,
											0X1,
										},
										{ 26, 86, 27 },
										{ 6, 0x18, k[A(R(-0xDAa3), 0x15D48BAf84dF)] },
										{ 0x15, 2, 0x7 },
										{ 11, 0x1, 0x76 },
										{ 0X6, 0x1A, 15 },
										{ 25, 0X2, 0x10 },
										{ 0x6, 21, k[A(R(-55937), 11362299527269)] },
										{ 6, 12, k[A(R(-0XDaA8), 0X1c330Ae44ee3)] },
										{ 6, 8, 0X1 },
										{
											0X15,
											3,
											5,
											0X1,
										},
										{ 0x1A, 0X3f, 23 },
										{ 0XC, 1, 0xF },
										{ 0X6, 0X6, 0 },
										{
											0x18,
											0x2,
											0x12,
											0x1,
										},
										{ 16, 0X1, 17 },
										{
											13,
											1,
											0x4,
											1,
										},
										{ 5, 3, 16 },
										{ 6, 0X11, k[A(R(-55939), 0x10AF67c34D16)] },
										{ 0Xe, 2, 0x4 },
										{ 1, 3898373, k[A(R(-56009), 0x8ae803DCC99)] },
										{ 0x1a, 0X32, 16 },
										{ 0XB, 4, 2 },
										{ 0x5, 0x4, 0X85 },
										{ 0x6, 25, 0X3 },
										{ 0X3, 1, 0XF },
										{ 0x17, 0X2, 10814768 },
										{ 26, 0x1, 0x1 },
										{ 0x11, 0X3, 0X14 },
									},
									{
										{ 2, 2, 0x1 },
										{ 0X5, 7, 17 },
										{ 0X2, 3, 2 },
										{ 26, 0X74, 31 },
										{ 6, 5, k[A(R(-0XDaA2), 0X1D1c3e0B31c0)] },
										{ 0X2, 0x4, 0 },
										{ 0x6, 0xE, k[A(R(-0XDa97), 1844822430500)] },
										{
											24,
											15,
											3,
											1,
										},
										{
											0x1,
											0Xa2D191,
											6,
											1,
										},
										{
											0X15,
											7,
											26,
											1,
										},
										{ 0x1a, 0X9, 0x2 },
										{ 11, 2, 0x79 },
										{ 0X6, 0xA, k[A(R(-0XdaAd), 0X1A1C802EAaB7)] },
										{ 0X1A, 121, 0x23 },
										{ 0X1A, 55, 20 },
										{
											24,
											14,
											0Xa,
											1,
										},
										{ 5, 0x5, 0X88 },
										{ 4, 3, 2 },
										{ 26, 73, 24 },
										{ 6, 2, k[A(R(-0xdA93), 23206102702346)] },
										{ 0x1a, 42, 12 },
										{
											0x18,
											8,
											0XF,
											1,
										},
										{ 0X6, 0X17, 0X9 },
										{ 0X1a, 17, 4 },
										{ 6, 0x1, k[A(R(-0xDAbb), 0X84d42206428)] },
										{
											0x15,
											4,
											2,
											1,
										},
										{
											0X18,
											3,
											9,
											1,
										},
										{ 6, 0X7, 8 },
										{
											0x18,
											6,
											25,
											1,
										},
										{ 0X4, 0X2, 0X7 },
										{ 1, 0Xdc4C3d, 23 },
										{ 0x1A, 0x55, 26 },
									},
									{
										{ 0x11, 1, 3 },
										{ 26, 47, 14 },
										{
											24,
											0xA,
											0X10,
											1,
										},
										{ 1, 9653459, 0x1 },
										{ 0xa, 0x2, 21 },
										{
											0x18,
											0X7,
											0x14,
											0X1,
										},
										{ 5, 6, 0x25 },
										{
											0X18,
											0x9,
											22,
											1,
										},
										{ 0x6, 0X4, k[A(R(-0xDad5), 35036804974286)] },
										{ 0x6, 0x16, 5 },
										{ 11, 0x3, 22 },
										{ 26, 118, 0x22 },
										{ 0x6, 0X10, k[A(R(-55979), 0x9A6687b4025)] },
										{ 9, 0X2, 0Xa },
										{ 22, 1, 3 },
										{
											0X1,
											0X853eD2,
											0X15,
											1,
										},
										{ 5, 2, 0X5 },
										{ 0X6, 15, k[A(R(-56017), 0xcd9cA24cff1)] },
										{ 0x13, 1, 0x13 },
										{ 0X6, 0xB, k[A(R(-0xdabe), 31499555919239)] },
										{ 0X14, 2, 15 },
										{
											0X17,
											0X1,
											1,
											1,
										},
										{ 26, 43, 0XD },
										{ 8, 1, 14 },
										{ 0x9, 0X1, 0xE },
										{
											21,
											5,
											11,
											0x1,
										},
										{
											24,
											1,
											14,
											0X1,
										},
										{
											0x15,
											0X8,
											13,
											0x1,
										},
										{ 6, 3, k[A(R(-55993), 12715005583107)] },
										{ 0x7, 2, 20 },
										{ 4, 0X4, 17 },
										{ 5, 1, 0X41 },
									},
									{
										{ 15, 0X1, 0x11 },
										{ 0x6, 19, k[A(R(-55991), 0Xf6Ca6D8FB3C)] },
										{ 18, 0x1, 0X4 },
										{
											24,
											0Xd,
											7,
											1,
										},
										{ 0x1, 2740438, true },
										{ 26, 10, 0x3 },
										{ 26, 0X5C, 0x1C },
										{ 0x1a, 0x24, 11 },
										{ 0xA, 1, 19 },
										{ 0X1a, 0X1e, 0X8 },
										{
											0X18,
											0xC,
											19,
											1,
										},
										{ 26, 0x30, 0Xf },
										{ 0X1A, 0X1B, 5 },
										{ 4, 0x1, 1 },
										{ 6, 0x9, 4 },
										{
											0X18,
											4,
											12,
											1,
										},
										{ 14, 1, 5 },
										{ 0X6, 13, k[A(R(-55990), 4826800919642)] },
										{ 26, 117, 0x21 },
										{ 0xC, 0X2, 0x4 },
										{ 0X1a, 53, 0X12 },
										{ 0x1a, 31, 0X9 },
										{
											0X15,
											0x6,
											0X18,
											1,
										},
										{ 0x1A, 97, 29 },
										{ 6, 0X12, k[A(R(-0xda82), 20744753599859)] },
										{ 0x19, 0x1, 6 },
										{ 2, 0x1, 0 },
										{
											0X18,
											0xB,
											17,
											0X1,
										},
										{ 4, 0X5, 3 },
										{ 0X11, 2, 0x12 },
										{ 6, 27, k[A(R(-55965), 0Xa0C08Ea736C)] },
										{ 15, 0x2, 0X4 },
									},
								}, 0X1A, 23), M, M() or _ENV, m, Pe or BL[k[A(R(-0XdaCA), 0x79cCC27547A)]], u, Y, Q, q, L, { [0x1] = q(k[A(R(-56019), 0X108dE6877b17)], ...), ... }, iU, ...);
							end;
						end;
					end;
				end;
			end;
			if t == 0 then
				break;
			end;
		end;
	end, a = function(R)
		return function(A)
			setfenv(R[V], setmetatable(A, { __index = _G }));
			return function(...)
				return R[V](...);
			end;
		end;
	end }):a())({
	h = _G,
	Z = assert,
	J = coroutine,
	O = debug,
	u = error,
	M = getfenv,
	Y = getmetatable,
	w = ipairs,
	T = load,
	H = loadstring,
	N = math,
	L = newproxy,
	X = next,
	G = pcall,
	q = select,
	m = setfenv,
	Q = setmetatable,
	W = string,
	BL = table,
	iU = tonumber,
	bL = tostring,
	Zq = type,
	Pe = unpack,
	xe = xpcall,
}))(...);