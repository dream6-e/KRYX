-- obfuscated by Prometheus0x5b
local g = newproxy();
return ((({ [g] = function(...)
		local g;
		local function z(z)
			local d;
			local A = yX.unpack or nb;
			local function f(...)
				return { n = u("#", ...), ... };
			end;
			local function e(A)
				if A == 88335 then
					d = f(g[z - 0xB10]);
					return nil;
				end;
			end;
			local S = 88335;
			while S do
				S = e(S);
			end;
			if d then
				return A(d, 1, d.n);
			end;
		end;
		local d, A;
		local f;
		local e;
		local S;
		local U;
		local r;
		local function I(g)
			local z;
			local d = yX.unpack or nb;
			local function A(...)
				return { n = u("#", ...), ... };
			end;
			local function f(d)
				if d == 0Xf9f9 then
					z = A(((g * 0X19660D + 0x3C6Ef35f)) % 0x100000000);
					return nil;
				end;
			end;
			local e = 0xf9f9;
			while e do
				e = f(e);
			end;
			if z then
				return d(z, 1, z.n);
			end;
		end;
		local function j(g, z, d)
			local A;
			local f;
			local e;
			local S = yX.unpack or nb;
			local function r(...)
				return { n = u("#", ...), ... };
			end;
			local function j(A, f, S)
				if 563055e-1 > A then
					if A < 0x81Ef then
						if A == 0X69Bb then
							for g = 1, 0X7, 0x1 do
								f = I(f);
								S[g] = f;
							end;
							return 90083, f, S;
						end;
					else
						if A == 0x9A23 then
							S = {};
							return 27067, f, S;
						end;
					end;
				else
					if A > 816175e-1 then
						if A == 0x15fE3 then
							e = r({
									((S[0x1] % 0x40000)) * 0X2 + 1,
									S[0X2] % 0x40000,
									S[3] % 65536,
									((S[4] % 262144)) * 2 + 0x1,
									S[5] % 1024,
									S[0x6],
									S[7],
								});
							return nil, f, S;
						end;
					else
						if A == 73152 then
							f = (((((U * 0X9e3779B1) % 0x100000000 + g * 0x9E37) + z * 0x61) + d)) % 4294967296;
							return 39459, f, S;
						end;
					end;
				end;
			end;
			local y = 0x11DC0;
			while y do
				y, A, f = j(y, A, f);
			end;
			if e then
				return S(e, 1, e.n);
			end;
		end;
		local function y(g, z)
			local d;
			local A;
			local f;
			local e = yX.unpack or nb;
			local function S(...)
				return { n = u("#", ...), ... };
			end;
			local function U(d, A, e)
				if d < 0X7478 then
					if d < 10212 then
						if d == 0X1311 then
							e = g[14504425];
							return 42893, A, e;
						end;
					else
						if d < 0X4D15 then
							if d == 0X3Cb7 then
								if not A then
									f = S();
									return nil, A, e;
								end;
								return 50966, A, e;
							end;
						else
							if d == 23923 then
								z[0x2] = z[2] + A[1];
								return 4881, A, e;
							end;
						end;
					end;
				else
					if 0X9985 > d then
						if d == 0x8B7d then
							A = g[8732370];
							return 15543, A, e;
						end;
					else
						if d > 469295e-1 then
							if d == 0Xc716 then
								z[0X1] = z[1] + #g[3898373];
								return 23923, A, e;
							end;
						else
							if d == 0Xa78D then
								if e then
									for g = 0X1, #e, 0X1 do
										y(e[g], z);
									end;
								end;
								return nil, A, e;
							end;
						end;
					end;
				end;
			end;
			local r = 0x8b7d;
			while r do
				r, d, A = U(r, d, A);
			end;
			if f then
				return e(f, 0X1, f.n);
			end;
		end;
		local function x(g, f, e)
			local U;
			local I;
			local j;
			local y, v, P, V, F, R;
			local t, c, s, D, b;
			local B;
			local k;
			local i, C;
			local E;
			local n;
			local N = yX.unpack or nb;
			local function p(...)
				return { n = u("#", ...), ... };
			end;
			local function o(U, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N)
				if U > 262795e-1 then
					if U < 432565e-1 then
						if 35052 > U then
							if U < 314895e-1 then
								if U == 0X6E62 then
									v, P, V, F, R, t = I[3], I[4], I[0x5], I[0X6], I[7], I[0x8];
									return 84957, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
								end;
							else
								if U == 34721 then
									C, E = {}, 0X1;
									return 0x42E2, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
								end;
							end;
						else
							if U < 0X918b then
								if U == 0x8A37 then
									k = ((e[6] + f * 7919)) % 4294967296;
									return 81103, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
								end;
							else
								if U == 39135 then
									n = p(f);
									return nil, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
								end;
							end;
						end;
					else
						if 0X11EfC > U then
							if U > 566055e-1 then
								if U == 0X10129 then
									g[3898373] = C;
									return 23449, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
								end;
							else
								if U == 0XB912 then
									y = I[1];
									return 0x6E62, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
								end;
							end;
						else
							if U < 0x14456 then
								if U == 81103 then
									i = ((e[7] + f * 104729)) % 0x100000000;
									return 0X87A1, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
								end;
							else
								if U == 0x14bDd then
									c, s, D, b, B = e[0x1], e[2], e[0X3], e[0X4], e[5];
									return 35383, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
								end;
							end;
						end;
					end;
				else
					if U > 180165e-1 then
						if U < 216685e-1 then
							if U < 193995e-1 then
								if U == 0X49df then
									N = g[0XDD51e9];
									return 7999, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
								end;
							else
								if U == 0x4Db0 then
									I = g[0X853ED2];
									return 24301, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
								end;
							end;
						else
							if U > 23875 then
								if U == 0x5eed then
									if not I then
										n = p(f);
										return nil, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
									end;
									return 0Xf27, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
								end;
							else
								if U == 0x5b99 then
									g[8732370] = nil;
									return 0x49DF, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
								end;
							end;
						end;
					else
						if U > 0x1733 then
							if U > 125605e-1 then
								if U == 0x42e2 then
									for g = 1, y, 1 do
										local f, e = {}, 0;
										for U = 0X1, #t, 1 do
											local r = t[U];
											local I, y = 0, 1;
											for f = 0X1, r[3], 0X1 do
												e = e + 0x1;
												local U, x = 0X18, 4;
												if f == r[3] then
													U, x = r[0x4], r[0X5];
												end;
												local v = 0x2 ^ U;
												local P = 0;
												for g = 0X1, x, 0X1 do
													P = P * 0X40 + S[DU[A[d(z(2851), 0X1c13F6D53376)]](j, E)];
													E = E + 1;
												end;
												local V = ((((k * c + i * s) + g * D) + e * B)) % 0x100000000;
												local F = V % 67108864;
												local R = ((F * F)) % 0X100000000;
												k = (((R + i) + g)) % 0X100000000;
												i = (((V + k) + e)) % 4294967296;
												I = I + ((((P - ((k * b + i)) % v)) % v)) * y;
												y = y * 0x1000000;
											end;
											for g = r[1], r[0x2], 1 do
												local z = v[g];
												local d = I % z;
												I = ((I - d)) / z;
												f[g] = d;
											end;
										end;
										local U = {};
										U[1] = f[0X1] + 1;
										local I, y = f[0X2], f[3];
										for g = 0x1, I, 1 do
											local z = f[0x3 + g];
											local d = r[g];
											if y % 2 == 1 then
												U[d] = F[(z - V[g]) + 0x1];
											else
												U[d] = z + P[g];
											end;
											y = ((y - y % 0X2)) / 0X2;
										end;
										local x = R[g];
										if x then
											U[0x4a650f] = x;
										end;
										C[g] = U;
									end;
									return 0x10129, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
								end;
							else
								if U == 0x1f3F then
									if N then
										for g = 1, #N, 1 do
											f = x(N[g], f + 0X1, e);
										end;
									end;
									return 0X98DF, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
								end;
							end;
						else
							if U == 3879 then
								j = g[0X3B7c05];
								return 47378, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E, N;
							end;
						end;
					end;
				end;
			end;
			local a = 19888;
			while a do
				a, U, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E = o(a, U, I, j, y, v, P, V, F, R, t, c, s, D, b, B, k, i, C, E);
			end;
			if n then
				return N(n, 0X1, n.n);
			end;
		end;
		local function v(g, z, d)
			local A;
			local f;
			local e;
			local S;
			local U = yX.unpack or nb;
			local function r(...)
				return { n = u("#", ...), ... };
			end;
			local function I(A, f, e, U)
				if A < 39353 then
					if 0X74c5 > A then
						if 0x3e39 > A then
							if A == 0Xf91 then
								e = f[d];
								return 91892, f, e, U;
							end;
						else
							if A == 0X6cE1 then
								for z = 0x1, #g, 0x1 do
									local d = g[z];
									for g = 0X1, #d, 0X1 do
										local z = d[g];
										local A = z[0x3];
										if z[4] then
											A = f[A];
										end;
										f[z[1]][z[0X2]] = A;
									end;
									g[z] = nil;
								end;
								return 3985, f, e, U;
							end;
						end;
					else
						if A < 0x8433 then
							if A == 0X7cA9 then
								S = r(e);
								return nil, f, e, U;
							end;
						else
							if A == 0X8bbD then
								x(e[1], 1, j(U[0X1], U[0x2], e[0X2]));
								return 0x7cA9, f, e, U;
							end;
						end;
					end;
				else
					if A < 0X10aaB then
						if 437875e-1 > A then
							if A == 0XA7b5 then
								for g = 0X1, z, 1 do
									f[g] = {};
								end;
								return 27873, f, e, U;
							end;
						else
							if A == 0xAE62 then
								y(e[1], U);
								return 35773, f, e, U;
							end;
						end;
					else
						if A > 934845e-1 then
							if A == 95077 then
								f = {};
								return 0Xa7B5, f, e, U;
							end;
						else
							if A == 0X166f4 then
								U = { 0, 0 };
								return 0XAe62, f, e, U;
							end;
						end;
					end;
				end;
			end;
			local v = 0X17365;
			while v do
				v, A, f, e = I(v, A, f, e);
			end;
			if S then
				return U(S, 0x1, S.n);
			end;
		end;
		local P = 1;
		while true do
			if P <= 0x5 then
				if P <= 2 then
					if P <= 1 then
						if P == 0X1 then
							g = {
									"cA5274vr1",
									"cojRW2EKiH2zPWpp1NBg/LZ/C7s==",
									"c/PbSve5O",
									"6/XgN`%)_$",
									"cBco9KDPpas==",
									"cjJ5YzHk=",
									"6",
									"c6fJ0Dmx8Hmg9Noht925k6BKWnjvSPIOGvK4+/fEoPHxHX+t6A8BOR7Rz",
									"cHZaiud3=",
									"cBgzC8W7t",
									"6Xe\\tK",
									"6:btGj",
									"c6GIPH6ryF91Au9X=",
									"cBGrJ2SQv",
									"cxE3TUHt7hN==",
									"c5LUk3qHC",
									"czXXfmLrwXJEcO1UxrOFgvuHfrOXx4+LcfDGO27Gb0TytFbGJjyWHTdfhSghGjP04KH2=",
									"cH6mt9yLA9s==",
									"6!FPeTUR\'7Kr2",
									"6DX>oh4gD-+*9IR5fN*E&\\T82(W;X?Ja?r",
									"ch8CUd2==",
									"6K54Ycj4l-dX!",
									"6:6C+E\'Pp^8A>ZXs0p?H[-W;j!8_<Tq)*8mTg_+tfNu@=1^$ES?#Tqi*a$>`8",
									"cmoubpErRTk==",
									"cbs==",
									"6*1",
									"6GZ17S3=#+irDFq!&@]VjnR72TL2CD7XC,FluNPa3OiVlFNF\\*6+J^MfIH%-`dE<9%EQeM4^n2[hVm$>D",
									"cJb4LM0qrOjSk6HfKbON=",
									"cZTxge3dU",
									"6&m#5B^93I-`1c_Ost!?S\"W)BEu5!^4KDGXu4Emk()J#]#s%XZ\"@\\",
									"cFmH3B2q=",
									"6CQ",
									"c5UqXF4vA4LUVBs==",
									"6HOjj_Ppg9qIlj-rEWOpjH<,[Q.#nlY#!lgoE<",
									"cJvqs60I3G+WU1O6Wg/ygUa4tZ2==",
									"69do9@M\\",
									"cGVtj",
									"6`@@7!!L",
									"ckqDO2CuLLUejW0FQiYFTh2==",
									"ceg43+jSfGEls8k==",
									"cmBFEq2==",
									"cE1ikRtEGb1tl5m6jDbaFQWj9N1I0VwzHfNJVEopn8rW=",
									"cPdW=",
									"c3SW5NTeR",
									"cOzpdjzCLdxhrak==",
									"cAqvBBnzD",
									"c92==",
									"6BFFb_",
									"cp3OJUN==",
									"ctd31/KNQ1Gp=",
									"6h_=`)mV<EXs!cQZV1^BHP9J1JY\\c`",
									"c5KIm5K1q",
									"6K`",
									"6MDB?rK*9iR;lqN)j$m8)j*Z)`*sai+;J.2Qi_?;@4=E)j-IoNYO*@,$KJaii8]OY",
									"ceUc364eh",
									"cMVohc2QFu2x6Ig/f5k4QOa2=",
									"cZOb2ks==",
									"cd4z85SW=",
									"6K\\,Q",
									"c6GICuZrS/2==",
									"6X>Jds",
									"6kF",
									"cO6IXOdqBG1dRAc+Eq5QxOzpfO9R4oVE5E63=",
									"665qicX9E]",
									"6cl4J%qklfc",
									"cIk==",
									"6t\\",
									"cZ0GcA2==",
									"cp2==",
									"6Hj=F=V]bP=W#NMle2",
									"cNiKQOX7TTfX5NZz5jpkRoopbt6+YsiWeFXWmbfmHTcf+3JfVYMCBn0F1+kBYazk07ed/dMcNlD+jdN8EsBxjj4/6eTBM58EsQ2uE9O0h49p=",
									"6hj,u[_/",
									"68@1e$Vd#",
									"ctk6R+N==",
									"cWhr1p32BO02U8CA4Bwl6Us8eTCgJAajLf4EhrWpk1+HtNTYkQbDcQUFEDSpOCQDAXqdxUz4MvJLtTgcAdIZJdSzWdOwgU+990PQhGUQhq20BQ1rRWWk/7StkI2fKCq4lbPk3EGxQA7q8VDKsC/HFwBBBtKzJK+EC+RlLumOz8ofSCEYXi7vDgKH+jRJhUg0S0cDnydRkLxTN0tNKKISDkd9HVPh4EG8KdgjDQ0vcAVZu79H1O4VsjsdjlIyNMUEQ8lz2H4QUsGSoqTGC2SQqJttenZjYA8JCxvoEIv+TJSgVQSjBx+uyoLPmDxG4s/cSxIhhM6yu/nIBmMPt6q7wR5u8N48YVvkngYZ6GpJU+cewRNCyImUidPCvkwQmwKFBcQlPRKlyRBwqNdmEICbPrkPKJjXQlduuekSzz9KyGAa5AZhdxaLaRjHT9eT8+j4kK7sqFFMLDphC3ztYTwoHGB35rj5QNeJX5LvFEOWPnwyhrIwhjz4cJSME1wU5anCKWTn1i/USCh0oR9iF7FX44aX4KX4I4Q4ACQzcsmYe+9mUcz2G4v4BGvleEJyHAnUobVysKQGNzlle2W/x8RbouXauJD7VKZ9YEyIqDtW7JhgdUQC3ZMrNp289176u1krDYth9HtY3LRi45Sk6sg+qJ3ej5ktR3hnLJOqyVrr1/d1CU9Ct++RHCyJ5ib51H3B1j+L0jRJZiz60Re6RsGQkbOWIZPdi1HyHZCVhO/TnkNh0tvo9L1EULNmewttgBN==",
									"6GC",
									"61O",
									"6[+",
									"6jciHGJ0+(u",
									"6<U@!tEO",
									"64eQb\'HqL",
									"cK/7M",
									"cBq/eYE/Q",
									"6[i",
									"6C.",
									"6?\\^JX_/",
									"cDm1I",
								};
							P = 0X2;
						end;
					else
						if P == 2 then
							for z, d in Z({ { 1, 87 }, { 1, 0x41 }, { 66, 87 } }) do
								while d[1] < d[2] do
									g[d[1]], g[d[0X2]], d[0X1], d[0x2] = g[d[2]], g[d[0x1]], d[1] + 1, d[0x2] - 1;
								end;
							end;
							P = 0x3;
						end;
					end;
				else
					if P <= 3 then
						if P == 0x3 then
							do
								local z = DU.char;
								local d = {
										s = 0X20,
										["7"] = 0xf,
										k = 48,
										I = 61,
										x = 18,
										["2"] = 0,
										p = 0x28,
										f = 0x1,
										["+"] = 0x33,
										["6"] = 0X17,
										["9"] = 0X6,
										R = 58,
										j = 0x27,
										L = 13,
										C = 41,
										["1"] = 5,
										["4"] = 0X3,
										i = 0X2f,
										["8"] = 12,
										J = 0xe,
										K = 0x36,
										q = 52,
										n = 36,
										G = 0X35,
										r = 0X11,
										o = 26,
										g = 11,
										h = 59,
										B = 31,
										T = 56,
										X = 0x14,
										d = 0x37,
										y = 0X21,
										W = 0X3C,
										l = 21,
										z = 7,
										D = 63,
										["3"] = 0x8,
										["5"] = 0X18,
										a = 0x31,
										U = 10,
										M = 0X2c,
										P = 45,
										t = 0x9,
										O = 0X2a,
										v = 43,
										e = 28,
										b = 0x16,
										["/"] = 30,
										A = 34,
										H = 25,
										c = 0X13,
										w = 50,
										F = 29,
										E = 0X2,
										V = 35,
										m = 46,
										Q = 4,
										Z = 38,
										["0"] = 57,
										N = 16,
										u = 27,
										Y = 62,
										S = 37,
									};
								local A = Pn;
								local f = g;
								local e = DU.len;
								local S = {
										W = 0x35,
										["\\"] = 60,
										X = 0X1f,
										["("] = 0x11,
										["^"] = 0x40,
										[")"] = 73,
										d = 6,
										n = 21,
										j = 27,
										B = 50,
										["\""] = 0x1C,
										["]"] = 7,
										[";"] = 63,
										["$"] = 0X52,
										_ = 67,
										c = 40,
										["8"] = 0X3a,
										L = 0x42,
										["?"] = 0x24,
										E = 0X48,
										["9"] = 68,
										["!"] = 0xe,
										K = 0X4a,
										V = 22,
										g = 52,
										["0"] = 33,
										["%"] = 0X1D,
										o = 0x3b,
										m = 0xa,
										["#"] = 0x3,
										R = 23,
										F = 78,
										k = 0x13,
										["1"] = 0x2d,
										Y = 65,
										["@"] = 0X10,
										["["] = 0X38,
										u = 20,
										q = 1,
										I = 0X2c,
										["6"] = 0X25,
										t = 0x19,
										N = 0x4C,
										[":"] = 0,
										["7"] = 0X4,
										U = 0X31,
										C = 0x8,
										P = 0X4D,
										f = 15,
										r = 0X47,
										["5"] = 84,
										[">"] = 55,
										["="] = 51,
										A = 0x2E,
										["\'"] = 0X20,
										O = 0X1A,
										M = 34,
										i = 48,
										["+"] = 75,
										[","] = 0X5,
										b = 70,
										H = 0x2B,
										["/"] = 41,
										["."] = 0x2,
										e = 80,
										["<"] = 0x36,
										h = 9,
										s = 11,
										J = 18,
										["4"] = 61,
										G = 0x18,
										["`"] = 0x2F,
										["3"] = 62,
										l = 38,
										Z = 0X51,
										["2"] = 57,
										D = 12,
										a = 69,
										["*"] = 0X27,
										S = 13,
										["&"] = 0x4F,
										p = 0X53,
										["-"] = 0X23,
										T = 42,
										Q = 0X1E,
									};
								local U = yX.insert;
								local r = h.floor;
								local I = DU.sub;
								local j = yX.concat;
								for g = 1, #f, 1 do
									local y = f[g];
									if A(y) == "string" then
										local A = I(y, 0X1, 1);
										if A == "c" then
											y = I(y, 2);
											local A = e(y);
											local S = {};
											local x = 0X1;
											local v = 0;
											local P = 0;
											while x <= A do
												local g = I(y, x, x);
												local f = d[g];
												if f then
													v = v + f * (0x40 ^ ((3 - P)));
													P = P + 0x1;
													if P == 0X4 then
														P = 0;
														local g = r(v / 65536);
														local d = r((v % 0X10000) / 0x100);
														local A = v % 0X100;
														U(S, z(g, d, A));
														v = 0;
													end;
												elseif g == "=" then
													U(S, z(r(v / 65536)));
													if x >= A or I(y, x + 0X1, x + 1) ~= "=" then
														U(S, z(r((v % 65536) / 256)));
													end;
													break;
												end;
												x = x + 1;
											end;
											f[g] = j(S);
										elseif A == "6" then
											y = I(y, 0X2);
											local d = e(y);
											local A = {};
											local x = 1;
											while x <= d do
												local g = (d - x) + 1;
												local f = g >= 0X5 and 5 or g;
												local e = 0;
												local j = f > 0X1;
												for g = 0, 0X4, 0X1 do
													local z;
													if g < f then
														local d = I(y, x + g, x + g);
														z = S[d];
														if not z then
															j = false;
															break;
														end;
													else
														z = 0x54;
													end;
													e = e * 85 + z;
												end;
												if j then
													local g = r(e / 16777216) % 0x100;
													local d = r(e / 0x10000) % 256;
													local S = r(e / 256) % 256;
													local I = e % 256;
													if f == 5 then
														U(A, z(g, d, S, I));
													elseif f == 0x4 then
														U(A, z(g, d, S));
													elseif f == 3 then
														U(A, z(g, d));
													elseif f == 0X2 then
														U(A, z(g));
													end;
												end;
												x = x + f;
											end;
											f[g] = j(A);
										end;
									end;
								end;
							end;
							P = 4;
						end;
					else
						if P <= 4 then
							if P == 0x4 then
								do
									local g = 2;
									local f = M({}, { [z(2870)] = function(g, d)
												local A;
												local f;
												local e = yX.unpack or nb;
												local function S(...)
													return { n = u("#", ...), ... };
												end;
												local function U(A, e)
													if 194395e-1 > A then
														if A == 12922 then
															f = S(e);
															return nil, e;
														end;
													else
														if 0x98a4 > A then
															if A == 25957 then
																g[d] = e;
																return 0X327A, e;
															end;
														else
															if A == 0xcbE3 then
																e = DU[z(0xB5C)](d - 0X1);
																return 25957, e;
															end;
														end;
													end;
												end;
												local r = 52195;
												while r do
													r, A = U(r, A);
												end;
												if f then
													return e(f, 0X1, f.n);
												end;
											end });
									local e = 0;
									local S = DU[z(2908)];
									local U = h[z(2906)];
									local r = {};
									local function I()
										local z;
										local d;
										local A;
										local f = yX.unpack or nb;
										local function S(...)
											return { n = u("#", ...), ... };
										end;
										local function I(z, d, f)
											if z < 530125e-1 then
												if z < 25845 then
													if z == 22966 then
														r[d] = nil;
														return 0X12dF5, d, f;
													end;
												else
													if z == 0X7034 then
														if #r == 0 then
															e = ((e * 173 + 25059149506393)) % 0x200000000000;
															repeat
																g = (g * 0x45) % 0X101;
															until g ~= 1;
															local z = g % 32;
															local d = 0xd - ((g - z)) / 32;
															local A = (U(e / 2 ^ d) % 4294967296) / 2 ^ z;
															local f = U((A % 1) * 0x100000000) + U(A);
															local S = f % 65536;
															local I = ((f - S)) / 0X10000;
															r = {
																	S % 0X100,
																	((S - S % 256)) / 0x100,
																	I % 256,
																	((I - I % 256)) / 0X100,
																};
														end;
														return 82093, d, f;
													end;
												end;
											else
												if z < 79697 then
													if z == 0X12df5 then
														A = S(f);
														return nil, d, f;
													end;
												else
													if z < 836115e-1 then
														if z == 82093 then
															d = #r;
															return 85130, d, f;
														end;
													else
														if z == 0x14c8a then
															f = r[d];
															return 22966, d, f;
														end;
													end;
												end;
											end;
										end;
										local j = 28724;
										while j do
											j, z, d = I(j, z, d);
										end;
										if A then
											return f(A, 1, A.n);
										end;
									end;
									local j = {};
									A = M({}, { [z(2870)] = j, [z(2910)] = nil });
									function d(d, A)
										local S;
										local U;
										local y = yX.unpack or nb;
										local function x(...)
											return { n = u("#", ...), ... };
										end;
										local function v(S, y)
											if S < 91765e-1 then
												if S == 2649 then
													y = j;
													return 15704, y;
												end;
											else
												if S > 0x6501 then
													if S == 0X8CAa then
														U = x(A);
														return nil, y;
													end;
												else
													if S == 0x3d58 then
														if (y[A]) then
															U = x(A);
															return nil, y;
														else
															r = {};
															local S = f;
															e = A % 35184372088832;
															g = A % 0Xff + 0X2;
															local U = #d;
															local j = {};
															local x = 0x4a;
															local v = DU[z(0XB37)];
															for g = 0x1, U, 1 do
																x = (((v(d, g) + I()) + x)) % 0x100;
																j[g] = S[x + 1];
															end;
															y[A] = yX[z(2862)](j);
														end;
														return 0X8CAA, y;
													end;
												end;
											end;
										end;
										local P = 0xa59;
										while P do
											P, S = v(P, S);
										end;
										if U then
											return y(U, 1, U.n);
										end;
									end;
								end;
								P = 5;
							end;
						else
							if P == 5 then
								f = {
										A[d(z(2865), 21938913374273)],
										A[d(z(0xb66), 9168340985163)],
										A[d(z(0xb3a), 0x1A593b59D7B5)],
										A[d(z(2856), 33782691908334)],
										A[d(z(2867), 16507780704733)],
										A[d(z(2919), 5046531312212)],
										A[d(z(2876), 0X1B9cef6F2edC)],
										A[d(z(2898), 9312617688411)],
										A[d(z(0xB4F), 5234810891253)],
										A[d(z(0Xb13), 30148495873983)],
										A[d(z(0xb5D), 363502625979)],
										A[d(z(0Xb3f), 0xf88CE6E2A76)],
										A[d(z(2843), 17604902082257)],
										A[d(z(2884), 0x166e5D29e0Ea)],
										A[d(z(2907), 22385638233149)],
										A[d(z(0Xb64), 10308366337475)],
										A[d(z(0xb58), 6205770317295)],
										A[d(z(2888), 17590307133160)],
										A[d(z(2872), 0x1f94DA543be9)],
										A[d(z(2897), 22257721754632)],
										A[d(z(0xb1f), 0x263ae8b87cA)],
										A[d(z(2899), 13534665285035)],
										A[d(z(2889), 2968672627795)],
										A[d(z(2844), 0X17e5DdC5FC7B)],
										A[d(z(0xb11), 29100632711479)],
										A[d(z(2854), 0x11CBAFcf9cbf)],
										A[d(z(0xb40), 24849009483288)],
										A[d(z(2864), 19650384567966)],
										A[d(z(0Xb1a), 33664092491491)],
										A[d(z(2853), 23566502440220)],
										A[d(z(2845), 0x1f08f0Cc61CE)],
										A[d(z(0xb32), 777869362023)],
										A[d(z(2878), 17505907222655)],
										A[d(z(2868), 0x106D2C91fB47)],
										A[d(z(2838), 15390363370044)],
										A[d(z(2849), 23225627542637)],
										A[d(z(2911), 7084445528695)],
										A[d(z(2877), 0X182e835a76A9)],
										A[d(z(2863), 0X93D21447132)],
										A[d(z(0XB46), 0x2e300E82b2f)],
										A[d(z(0XB2D), 8041220533839)],
										A[d(z(2892), 0X1225D850fdfa)],
										A[d(z(0xB22), 0x1656Ba86070e)],
										A[d(z(0xB4B), 2580645661277)],
										A[d(z(0XB4e), 14002661615271)],
										A[d(z(0xb56), 0x17c9A149c95D)],
										A[d(z(0xb63), 4394237615342)],
										A[d(z(0XB27), 24002620785887)],
										A[d(z(0xb2a), 11362299527269)],
										A[d(z(0xB1e), 0x1C330Ae44eE3)],
										A[d(z(0xb55), 18345546173718)],
										A[d(z(2912), 9545568865433)],
										A[d(z(2903), 32007137210816)],
										A[d(z(0xB61), 0x1Ad87FC5324)],
										A[d(z(0xB19), 28709711948471)],
										A[d(z(0xb4d), 0X151B1782190A)],
										A[d(z(2914), 0X84d42206428)],
										A[d(z(2887), 0X1fDda45086CE)],
										A[d(z(0xb59), 10610322128933)],
										A[d(z(2840), 14129538846705)],
										A[d(z(2848), 31499555919239)],
										A[d(z(2834), 0xb9071641f03)],
										A[d(z(0xb39), 0Xf6ca6D8Fb3c)],
										A[d(z(2900), 0X463D3C1145a)],
										A[d(z(2917), 20744753599859)],
										A[d(z(0XB2C), 0XA0C08EA736c)],
										A[d(z(0xb24), 8370021422202)],
										A[d(z(0Xb4A), 18201644071703)],
									};
								P = 6;
							end;
						end;
					end;
				end;
			else
				if P <= 0x8 then
					if P <= 6 then
						if P == 6 then
							e = A[d(z(2837), 0X1D4A54B85E74)];
							P = 0x7;
						end;
					else
						if P <= 7 then
							if P == 7 then
								S = {};
								P = 0X8;
							end;
						else
							if P == 0x8 then
								U = 0;
								P = 9;
							end;
						end;
					end;
				else
					if P <= 0x9 then
						if P == 9 then
							for g = 0X1, 0X40, 0x1 do
								local z = e:byte(g);
								S[z] = g - 0x1;
								U = U + z;
							end;
							P = 10;
						end;
					else
						if P <= 10 then
							if P == 10 then
								r = {
										5,
										2,
										3,
										0X4,
									};
								P = 0Xb;
							end;
						else
							if P == 0Xb then
								return ((function(g, z, d, A, e, S, U, r, I, j, y, x, ...)
									local v;
									local P, V, F, R, t, c, s, D, b, B, k, i, C, E, n, N, p, o, a, K, l, gg, gz, gY, gd, gu, gX, gA, gf, gq, ge, gJ, gL, gS, gh, gU, gr, gI, gj, gy, gx, gv, gQ, gm, gP, gV, gF, gw, gR, gO, gt, gc, gs, gD, gb, gT, gM, gH, gB, gk, gi, gC, gE, gn, gN, gW, gp, go;
									local ga, gZ;
									local gK;
									local gl;
									local gG, zg;
									local zz, zY;
									local zd, zu;
									local zX;
									local zA;
									local zf;
									local zq;
									local ze;
									local zJ;
									local zL;
									local zS;
									local zh;
									local function zU(...)
										local g;
										local z = yX.unpack or nb;
										local function d(...)
											return { n = u("#", ...), ... };
										end;
										local function A(z, ...)
											if z == 96591 then
												g = d({ [-15125997] = zz(s, ...), ... });
												return nil, ...;
											end;
										end;
										local f = 96591;
										while f do
											f = A(f, ...);
										end;
										if g then
											return z(g, 1, g.n);
										end;
									end;
									local zr;
									local zI;
									local zj;
									local zy;
									local zx;
									local zv;
									local zQ;
									local zm;
									local function zP(g)
										local function z(z)
											if z == 35950 then
												zg(gg .. zA(g), 0);
												return nil;
											end;
										end;
										local d = 35950;
										while d do
											d = z(d);
										end;
									end;
									local function zV()
										local g;
										local z;
										local d;
										local A = yX.unpack or nb;
										local function f(...)
											return { n = u("#", ...), ... };
										end;
										local function e(g, z, A)
											if g < 12612 then
												if g < 7020.5 then
													if g == 4030 then
														z = zJ and zJ();
														return 76990, z, A;
													end;
												else
													if g == 10011 then
														if not A then
															A = { [B] = 0, [k] = 0 };
															zx[z] = A;
														end;
														return 57621, z, A;
													end;
												end;
											else
												if g < 36417 then
													if g == 15213 then
														A = zx[z];
														return 10011, z, A;
													end;
												else
													if 67305.5 > g then
														if g == 57621 then
															d = f(A);
															return nil, z, A;
														end;
													else
														if g == 76990 then
															if not z then
																d = f(zy);
																return nil, z, A;
															end;
															return 15213, z, A;
														end;
													end;
												end;
											end;
										end;
										local S = 4030;
										while S do
											S, g, z = e(S, g, z);
										end;
										if d then
											return A(d, 1, d.n);
										end;
									end;
									local function zF(g, z)
										local d;
										local A;
										local f = yX.unpack or nb;
										local function e(...)
											return { n = u("#", ...), ... };
										end;
										local function S(d, f)
											if 75423.5 > d then
												if 53955.5 > d then
													if d == 43243 then
														f = (g[B] - z) + 1;
														return 64668, f;
													end;
												else
													if d == 64668 then
														if f < 1 then
															A = e(nil);
															return nil, f;
														end;
														return 97737, f;
													end;
												end;
											else
												if 91958 > d then
													if d == 86179 then
														if z == 0 then
															A = e(nil);
															return nil, f;
														end;
														return 43243, f;
													end;
												else
													if d == 97737 then
														A = e(g[f]);
														return nil, f;
													end;
												end;
											end;
										end;
										local U = 86179;
										while U do
											U, d = S(U, d);
										end;
										if A then
											return f(A, 1, A.n);
										end;
									end;
									local function zw(g, z)
										local d;
										local A;
										local f = yX.unpack or nb;
										local function e(...)
											return { n = u("#", ...), ... };
										end;
										local function S(d, f)
											if 28494.5 > d then
												if 14830 > d then
													if d == 13058 then
														f = zF(g, z);
														return 16602, f;
													end;
												else
													if d == 16602 then
														if f then
															if not f[1] and (ga and f[2]) then
																f[1] = ga(f[2]);
															end;
															A = e(f[1]);
															return nil, f;
														end;
														return 40387, f;
													end;
												end;
											else
												if 46457.5 > d then
													if d == 40387 then
														if ga then
															A = e(ga(z + 1));
															return nil, f;
														end;
														return nil, f;
													end;
												else
													if d == 52528 then
														if z == 0 then
															A = e(zv);
															return nil, f;
														end;
														return 13058, f;
													end;
												end;
											end;
										end;
										local U = 52528;
										while U do
											U, d = S(U, d);
										end;
										if A then
											return f(A, 1, A.n);
										end;
									end;
									local function zR(g, z, ...)
										local d;
										local function A(A, f)
											local e;
											local S;
											local U = yX.unpack or nb;
											local function r(...)
												return { n = u("#", ...), ... };
											end;
											local function I(e, U)
												if 39475.5 > e then
													if e == 29134 then
														S = r(U);
														return nil, U;
													end;
												else
													if e < 62749.5 then
														if e == 49817 then
															U = z(A, f);
															return 75682, U;
														end;
													else
														if e == 75682 then
															if #g ~= d then
																zg(gY, 2);
															end;
															return 29134, U;
														end;
													end;
												end;
											end;
											local j = 49817;
											while j do
												j, e = I(j, e);
											end;
											if S then
												return U(S, 1, S.n);
											end;
										end;
										local f;
										local e = yX.unpack or nb;
										local function S(...)
											return { n = u("#", ...), ... };
										end;
										local function U(e, ...)
											if 85018.5 > e then
												if e > 69079 then
													if e == 72167 then
														if Pn(z) ~= gz then
															f = S(zf(g, z, ...));
															return nil, ...;
														end;
														return 99642, ...;
													end;
												else
													if e == 65991 then
														f = S(zf(g, A, ...));
														return nil, ...;
													end;
												end;
											else
												if 98756 > e then
													if e == 97870 then
														if z == nil then
															f = S(zf(g, ...));
															return nil, ...;
														end;
														return 72167, ...;
													end;
												else
													if e == 99642 then
														d = #g;
														return 65991, ...;
													end;
												end;
											end;
										end;
										local r = 97870;
										while r do
											r = U(r, ...);
										end;
										if f then
											return e(f, 1, f.n);
										end;
									end;
									local function zO(g)
										local z;
										local d;
										local A;
										local f;
										local e;
										local S = yX.unpack or nb;
										local function U(...)
											return { n = u("#", ...), ... };
										end;
										local function r(z, d, A, f, S)
											if z < 73579.5 then
												if 37093 > z then
													if 16674.5 > z then
														if z == 2261 then
															d = zV();
															return 92766, d, A, f, S;
														end;
													else
														if z == 31088 then
															if Pn(g) == gz then
																if ga then
																	e = U(ga(g));
																	return nil, d, A, f, S;
																end;
																e = U(nil);
																return nil, d, A, f, S;
															end;
															return 2261, d, A, f, S;
														end;
													end;
												else
													if z < 51138.5 then
														if z == 43098 then
															e = U(zw(d, A));
															return nil, d, A, f, S;
														end;
													else
														if z == 59179 then
															if S == 0 and (d[B] > 0 and A > d[B]) then
																e = U(zg(gd, 2));
																return nil, d, A, f, S;
															end;
															return 87980, d, A, f, S;
														end;
													end;
												end;
											else
												if z > 94089 then
													if 96736.5 > z then
														if z == 95412 then
															f = zF(d, 1);
															return 98061, d, A, f, S;
														end;
													else
														if z == 98061 then
															S = f and f[5] or 0;
															return 59179, d, A, f, S;
														end;
													end;
												else
													if z > 90373 then
														if z == 92766 then
															A = gG(g) or 1;
															return 95412, d, A, f, S;
														end;
													else
														if z == 87980 then
															if S > 0 then
																if A <= S then
																	e = U(ga(A + 1));
																	return nil, d, A, f, S;
																end;
																local g = zF(d, A - S);
																if g then
																	if not g[1] and (ga and g[2]) then
																		g[1] = ga(g[2]);
																	end;
																	e = U(g[1]);
																	return nil, d, A, f, S;
																end;
																e = U(ga(A + 1));
																return nil, d, A, f, S;
															end;
															return 43098, d, A, f, S;
														end;
													end;
												end;
											end;
										end;
										local I = 31088;
										while I do
											I, z, d, A, f = r(I, z, d, A, f);
										end;
										if e then
											return S(e, 1, e.n);
										end;
									end;
									local function zt(g, z)
										local d;
										local A;
										local f = yX.unpack or nb;
										local function e(...)
											return { n = u("#", ...), ... };
										end;
										local function S(d, f)
											if d < 88991.5 then
												if 46430.5 > d then
													if d == 7259 then
														if zI[g] then
															zg(gA, 2);
														end;
														return 85602, f;
													end;
												else
													if d > 85669 then
														if d == 85736 then
															for d = 1, f[B], 1 do
																if f[d][2] == g then
																	f[d][1] = z;
																end;
															end;
															return 95570, f;
														end;
													else
														if d == 85602 then
															if gZ then
																gZ(g, z);
															end;
															return 85736, f;
														end;
													end;
												end;
											else
												if d > 93384.5 then
													if d > 95046 then
														if d == 95570 then
															A = e(g);
															return nil, f;
														end;
													else
														if d == 94522 then
															f = zV();
															return 92247, f;
														end;
													end;
												else
													if d == 92247 then
														if Pn(g) == gu then
															local d = zF(f, 1);
															local S = d and d[5] or 0;
															if S > 0 then
																if g <= S then
																	A = e(gZ(g + 1, z));
																	return nil, f;
																end;
																g = g - S;
															end;
															if g == 0 then
																zv = z;
																A = e();
																return nil, f;
															end;
															local U = zF(f, g);
															if U then
																U[1] = z;
																if gZ and U[2] then
																	gZ(U[2], z);
																end;
																A = e(U[2]);
																return nil, f;
															end;
															if gZ then
																A = e(gZ(g + 1, z));
																return nil, f;
															end;
															zg(gX, 2);
														end;
														return 7259, f;
													end;
												end;
											end;
										end;
										local U = 94522;
										while U do
											U, d = S(U, d);
										end;
										if A then
											return f(A, 1, A.n);
										end;
									end;
									local function zc(g, z)
										local d, A;
										local f;
										local e = yX.unpack or nb;
										local function S(...)
											return { n = u("#", ...), ... };
										end;
										local function U(d, A, e)
											if d > 39763 then
												if 73038 > d then
													if d == 61836 then
														f = S(A, e);
														return nil, A, e;
													end;
												else
													if d == 84240 then
														if A and gZ then
															gZ(A, zv);
														end;
														return 61836, A, e;
													end;
												end;
											else
												if d == 17690 then
													A, e = ze(g, z);
													return 84240, A, e;
												end;
											end;
										end;
										local r = 17690;
										while r do
											r, d, A = U(r, d, A);
										end;
										if f then
											return e(f, 1, f.n);
										end;
									end;
									local function zs(g, z)
										local d;
										local A;
										local f;
										local e;
										local S;
										local U;
										local r = yX.unpack or nb;
										local function I(...)
											return { n = u("#", ...), ... };
										end;
										local function j(d, A, f, e, S, r)
											if d > 40154.5 then
												if d > 54962 then
													if d > 73187.5 then
														if d > 91795 then
															if d == 96091 then
																if Pn(g) ~= n then
																	U = I(zg(g, z));
																	return nil, A, f, e, S, r;
																end;
																return 51048, A, f, e, S, r;
															end;
														else
															if d == 87499 then
																if r then
																	local z = r[4] or (r[3] and r[3][9653459]) or 0;
																	U = I(zg(((zQ or gf)) .. (o .. (z .. (gq .. g))), 0));
																	return nil, A, f, e, S, r;
																end;
																return 8765, A, f, e, S, r;
															end;
														end;
													else
														if d == 58876 then
															e = f and f[5] or 0;
															return 47124, A, f, e, S, r;
														end;
													end;
												else
													if 49086 > d then
														if d == 47124 then
															S = gG(z) or 1;
															return 29943, A, f, e, S, r;
														end;
													else
														if d == 51048 then
															A = zV();
															return 6036, A, f, e, S, r;
														end;
													end;
												end;
											else
												if d > 13350 then
													if d > 23939 then
														if 31564 > d then
															if d == 29943 then
																if S == 0 then
																	U = I(zg(g, 0));
																	return nil, A, f, e, S, r;
																end;
																return 33185, A, f, e, S, r;
															end;
														else
															if d == 33185 then
																if e > 0 then
																	U = I(zg(g, S));
																	return nil, A, f, e, S, r;
																end;
																return 17935, A, f, e, S, r;
															end;
														end;
													else
														if d == 17935 then
															r = zF(A, S);
															return 87499, A, f, e, S, r;
														end;
													end;
												else
													if 7400.5 > d then
														if d == 6036 then
															f = zF(A, 1);
															return 58876, A, f, e, S, r;
														end;
													else
														if d == 8765 then
															U = I(zg(g, S));
															return nil, A, f, e, S, r;
														end;
													end;
												end;
											end;
										end;
										local y = 96091;
										while y do
											y, d, A, f, e, S = j(y, d, A, f, e, S);
										end;
										if U then
											return r(U, 1, U.n);
										end;
									end;
									local function zD(...)
										local g;
										local z;
										local d;
										local A;
										local f;
										local e;
										local S;
										local U = yX.unpack or nb;
										local function r(...)
											return { n = u("#", ...), ... };
										end;
										local function I(g, z, d, A, f, e, U, ...)
											if g < 71402 then
												if g > 37224.5 then
													if g > 47833 then
														if g < 58270.5 then
															if g == 54202 then
																d = ...;
																return 62339, z, d, A, f, e, U, ...;
															end;
														else
															if g == 62339 then
																if d then
																	S = r(...);
																	return nil, z, d, A, f, e, U, ...;
																end;
																return 32985, z, d, A, f, e, U, ...;
															end;
														end;
													else
														if g == 41464 then
															if z == 0 then
																S = r(zg(ge, 2));
																return nil, z, d, A, f, e, U, ...;
															end;
															return 54202, z, d, A, f, e, U, ...;
														end;
													end;
												else
													if g < 32967.5 then
														if g == 32950 then
															f = zF(A, 1);
															return 95461, z, d, A, f, e, U, ...;
														end;
													else
														if g == 32985 then
															A = zV();
															return 32950, z, d, A, f, e, U, ...;
														end;
													end;
												end;
											else
												if 85079.5 > g then
													if 81841 > g then
														if g == 80465 then
															if Pn(U) == n then
																S = r(zg(((zQ or gf)) .. (o .. (e .. (gq .. U))), 0));
																return nil, z, d, A, f, e, U, ...;
															end;
															return 89545, z, d, A, f, e, U, ...;
														end;
													else
														if g == 83217 then
															U = z > 1 and zz(2, ...) or gJ;
															return 80465, z, d, A, f, e, U, ...;
														end;
													end;
												else
													if g < 88243.5 then
														if g == 86942 then
															z = zz(s, ...);
															return 41464, z, d, A, f, e, U, ...;
														end;
													else
														if g > 92503 then
															if g == 95461 then
																e = f and f[4] or 0;
																return 83217, z, d, A, f, e, U, ...;
															end;
														else
															if g == 89545 then
																S = r(zg(U, 0));
																return nil, z, d, A, f, e, U, ...;
															end;
														end;
													end;
												end;
											end;
										end;
										local j = 86942;
										while j do
											j, g, z, d, A, f, e = I(j, g, z, d, A, f, e, ...);
										end;
										if S then
											return U(S, 1, S.n);
										end;
									end;
									local function zb(g, ...)
										local z;
										local d;
										local A;
										local f;
										local e;
										local S = yX.unpack or nb;
										local function U(...)
											return { n = u("#", ...), ... };
										end;
										local function r(z, d, A, f, S, ...)
											if z > 80657.5 then
												if 88823.5 > z then
													if z == 86617 then
														e = U(gK(S, 1, S[-15125997]));
														return nil, d, A, f, S, ...;
													end;
												else
													if z > 91954 then
														if z == 92878 then
															if not S[1] then
																for g = A + 1, d[B], 1 do
																	d[g] = nil;
																end;
																d[B] = A;
																d[k] = f;
															end;
															return 86617, d, A, f, S, ...;
														end;
													else
														if z == 91030 then
															d = zV();
															return 30405, d, A, f, S, ...;
														end;
													end;
												end;
											else
												if 44390 > z then
													if z == 30405 then
														A = d[B];
														return 74698, d, A, f, S, ...;
													end;
												else
													if z > 66536.5 then
														if z == 74698 then
															f = d[k];
															return 58375, d, A, f, S, ...;
														end;
													else
														if z == 58375 then
															S = zU(zd(g, ...));
															return 92878, d, A, f, S, ...;
														end;
													end;
												end;
											end;
										end;
										local I = 91030;
										while I do
											I, z, d, A, f = r(I, z, d, A, f, ...);
										end;
										if e then
											return S(e, 1, e.n);
										end;
									end;
									local function zT(g, z, ...)
										local d;
										local A;
										local f;
										local e;
										local S;
										local U = yX.unpack or nb;
										local function r(...)
											return { n = u("#", ...), ... };
										end;
										local function I(d, A, f, e, U, ...)
											if 89017.5 > d then
												if d < 62828.5 then
													if d == 44102 then
														e = A[k];
														return 90788, A, f, e, U, ...;
													end;
												else
													if d < 84401 then
														if d == 81555 then
															S = r(gK(U, 1, U[-15125997]));
															return nil, A, f, e, U, ...;
														end;
													else
														if d == 87247 then
															if not U[1] then
																for g = f + 1, A[B], 1 do
																	A[g] = nil;
																end;
																A[B] = f;
																A[k] = e;
															end;
															return 81555, A, f, e, U, ...;
														end;
													end;
												end;
											else
												if d < 93033.5 then
													if d == 90788 then
														U = zU(zu(g, z, ...));
														return 87247, A, f, e, U, ...;
													end;
												else
													if d < 95695 then
														if d == 95279 then
															f = A[B];
															return 44102, A, f, e, U, ...;
														end;
													else
														if d == 96111 then
															A = zV();
															return 95279, A, f, e, U, ...;
														end;
													end;
												end;
											end;
										end;
										local j = 96111;
										while j do
											j, d, A, f, e = I(j, d, A, f, e, ...);
										end;
										if S then
											return U(S, 1, S.n);
										end;
									end;
									local function zM(g)
										local z;
										local d;
										local A = yX.unpack or nb;
										local function f(...)
											return { n = u("#", ...), ... };
										end;
										local function e(z, A)
											if z > 50470.5 then
												if z < 65291 then
													if z == 54696 then
														for z = 1, #g, 1 do
															local d = g:sub(z, z);
															if not DU[gL](gS, d, 1, true) then
																zg(gh, 2);
															end;
															if A[d] then
																zg(gU, 2);
															end;
															A[d] = true;
														end;
														return nil, A;
													end;
												else
													if z == 75886 then
														if Pn(g) ~= n then
															d = f();
															return nil, A;
														end;
														return 46245, A;
													end;
												end;
											else
												if z == 46245 then
													A = {};
													return 54696, A;
												end;
											end;
										end;
										local S = 75886;
										while S do
											S, z = e(S, z);
										end;
										if d then
											return A(d, 1, d.n);
										end;
									end;
									local function zH(g, z, d)
										local A;
										local f;
										local e;
										local S;
										local U;
										local r;
										local I;
										local j;
										local y = yX.unpack or nb;
										local function x(...)
											return { n = u("#", ...), ... };
										end;
										local function v(A, f, e, S, U, r, I, y)
											if A > 61204 then
												if A > 77016.5 then
													if 88813.5 > A then
														if A > 84259.5 then
															if A == 88002 then
																e = zV();
																return 97932, f, e, S, U, r, I, y;
															end;
														else
															if A == 80517 then
																for g = 1, #f, 1 do
																	local z = f:sub(g, g);
																	if z == B then
																		I[g] = r and r[11953363] or p;
																	elseif z == i then
																		I[g] = zQ;
																	elseif z == gI then
																		I[g] = (S and S[4]) or (r and r[9653459]) or -1;
																	elseif z == gj then
																		I[g] = U;
																	elseif z == gy then
																		I[g] = r and #((r[14467841] or {})) or 0;
																		I[g + 1] = r and r[2740438] or false;
																	else
																		I[g] = nil;
																	end;
																end;
																return 64198, f, e, S, U, r, I, y;
															end;
														end;
													else
														if A < 93778.5 then
															if A == 89625 then
																if Pn(g) == gr then
																	local A = zx[g];
																	if not A or A[B] == 0 then
																		j = x(zS(g, z, d));
																		return nil, f, e, S, U, r, I, y;
																	end;
																	local v = gG(z) or 0;
																	local P;
																	if v == 0 then
																		P = A[A[B]];
																	else
																		P = A[(A[B] - v) + 1];
																	end;
																	local V = d;
																	if Pn(V) ~= n then
																		j = x(zS(g, z, d));
																		return nil, f, e, S, U, r, I, y;
																	end;
																	zM(V);
																	if not P then
																		if Pn(V) ~= n then
																			j = x(nil);
																			return nil, f, e, S, U, r, I, y;
																		end;
																		local g = {};
																		j = x(gK(g, 1, #V));
																		return nil, f, e, S, U, r, I, y;
																	end;
																	local F = P[3];
																	local R = {};
																	for g = 1, #V, 1 do
																		local z = V:sub(g, g);
																		if z == B then
																			R[g] = F and F[11953363] or p;
																		elseif z == i then
																			R[g] = zQ;
																		elseif z == gI then
																			R[g] = P[4] or (F and F[9653459]) or -1;
																		elseif z == gj then
																			R[g] = P[2];
																		elseif z == gy then
																			R[g] = F and #((F[14467841] or {})) or 0;
																			R[g + 1] = F and F[2740438] or false;
																		else
																			R[g] = nil;
																		end;
																	end;
																	local t = #V;
																	if V:find(gy) then
																		t = t + 1;
																	end;
																	j = x(gK(R, 1, t));
																	return nil, f, e, S, U, r, I, y;
																end;
																return 70249, f, e, S, U, r, I, y;
															end;
														else
															if A == 97932 then
																if Pn(g) == gu then
																	local z = zF(e, 1);
																	local d = z and z[5] or 0;
																	if d > 0 then
																		if g <= d then
																			j = x(zS(g + 1, f));
																			return nil, f, e, S, U, r, I, y;
																		end;
																		g = g - d;
																	end;
																end;
																return 4982, f, e, S, U, r, I, y;
															end;
														end;
													end;
												else
													if 67223.5 > A then
														if A == 64198 then
															y = #f;
															return 14126, f, e, S, U, r, I, y;
														end;
													else
														if A < 71882.5 then
															if A == 70249 then
																f = z;
																return 29498, f, e, S, U, r, I, y;
															end;
														else
															if A == 73516 then
																I = {};
																return 80517, f, e, S, U, r, I, y;
															end;
														end;
													end;
												end;
											else
												if A > 34927.5 then
													if A < 51794 then
														if A < 44070.5 then
															if A == 40357 then
																r = S and S[3];
																return 73516, f, e, S, U, r, I, y;
															end;
														else
															if A == 47784 then
																j = x(gK(I, 1, y));
																return nil, f, e, S, U, r, I, y;
															end;
														end;
													else
														if A > 57007 then
															if A == 58210 then
																zM(f);
																return 88002, f, e, S, U, r, I, y;
															end;
														else
															if A == 55804 then
																if Pn(f) ~= n then
																	j = x(zS(g, f));
																	return nil, f, e, S, U, r, I, y;
																end;
																return 40357, f, e, S, U, r, I, y;
															end;
														end;
													end;
												else
													if 9554 > A then
														if A == 4982 then
															if Pn(g) == gu then
																if g == 0 then
																	if Pn(f) ~= n then
																		j = x(zS(g, f));
																		return nil, f, e, S, U, r, I, y;
																	end;
																	local z = {};
																	for g = 1, #f, 1 do
																		local d = f:sub(g, g);
																		if d == B then
																			z[g] = t;
																		elseif d == i then
																			z[g] = gv;
																		elseif d == gI then
																			z[g] = -1;
																		elseif d == gj then
																			z[g] = zH;
																		elseif d == gy then
																			z[g] = 0;
																		else
																			z[g] = nil;
																		end;
																	end;
																	j = x(gK(z, 1, #f));
																	return nil, f, e, S, U, r, I, y;
																end;
																S = zF(e, g);
																if not S then
																	if e[B] > 0 and Pn(f) == n then
																		local g = {};
																		local z = #f;
																		if f:find(gy) then
																			z = z + 1;
																		end;
																		j = x(gK(g, 1, z));
																		return nil, f, e, S, U, r, I, y;
																	end;
																	j = x(zS(g + 1, f));
																	return nil, f, e, S, U, r, I, y;
																end;
																U = S[2];
															else
																if not zr[g] then
																	j = x(zS(g, f));
																	return nil, f, e, S, U, r, I, y;
																end;
																U = g;
																S = { [2] = g, [3] = zr[g] };
															end;
															return 55804, f, e, S, U, r, I, y;
														end;
													else
														if 21812 > A then
															if A == 14126 then
																if f:find(gy) then
																	y = y + 1;
																end;
																return 47784, f, e, S, U, r, I, y;
															end;
														else
															if A == 29498 then
																if Pn(g) == gu and g < 0 then
																	zg(gx, 2);
																end;
																return 58210, f, e, S, U, r, I, y;
															end;
														end;
													end;
												end;
											end;
										end;
										local P = 89625;
										while P do
											P, A, f, e, S, U, r, I = v(P, A, f, e, S, U, r, I);
										end;
										if j then
											return y(j, 1, j.n);
										end;
									end;
									local function zB(...)
										local g;
										local z;
										local d, A, f;
										local e;
										local S;
										local U;
										local r = yX.unpack or nb;
										local function I(...)
											return { n = u("#", ...), ... };
										end;
										local function j(g, z, d, A, f, e, S, r, ...)
											if 37232 > g then
												if g > 19697.5 then
													if 29504 > g then
														if g == 22274 then
															z = zU(...);
															return 50202, z, d, A, f, e, S, r, ...;
														end;
													else
														if g == 36734 then
															U = I(yX[gm](S, gP) .. gP);
															return nil, z, d, A, f, e, S, r, ...;
														end;
													end;
												else
													if 10729.5 > g then
														if g == 4338 then
															if e ~= nil then
																S[#S + 1] = zA(e);
															end;
															return 37730, z, d, A, f, e, S, r, ...;
														end;
													else
														if g == 17121 then
															if e ~= nil or Pn(z[1]) ~= gr then
																r = r + 1;
															end;
															return 65216, z, d, A, f, e, S, r, ...;
														end;
													end;
												end;
											else
												if g > 45062.5 then
													if 47851.5 > g then
														if g == 45501 then
															if Pn(d) == gr then
																A = zx[d] or { [B] = 0 };
																e = z[2];
																f = gG(z[3]) or 0;
															else
																A = zV();
																e = d;
																f = gG(z[2]) or 1;
															end;
															return 44624, z, d, A, f, e, S, r, ...;
														end;
													else
														if g > 57709 then
															if g == 65216 then
																for g = r, 1, -1 do
																	local z = A[g];
																	if z then
																		local g = z[3];
																		local d = g and g[11953363] or p;
																		local A = z[4] or (g and g[9653459]) or 0;
																		local f = ((zQ or gf)) .. (o .. A);
																		if d ~= p then
																			f = f .. (gQ .. d);
																		end;
																		S[#S + 1] = f;
																	end;
																end;
																return 36734, z, d, A, f, e, S, r, ...;
															end;
														else
															if g == 50202 then
																d = z[1];
																return 45501, z, d, A, f, e, S, r, ...;
															end;
														end;
													end;
												else
													if g < 41177 then
														if g == 37730 then
															r = A[B] - f;
															return 17121, z, d, A, f, e, S, r, ...;
														end;
													else
														if g == 44624 then
															S = {};
															return 4338, z, d, A, f, e, S, r, ...;
														end;
													end;
												end;
											end;
										end;
										local y = 22274;
										while y do
											y, g, z, d, A, f, e, S = j(y, g, z, d, A, f, e, S, ...);
										end;
										if U then
											return r(U, 1, U.n);
										end;
									end;
									local zk;
									local zi;
									local function zC(g, z, d, A, f, e, S)
										local U, r;
										local I;
										local j, y, x, v, P, F, R, t, c;
										local s;
										local D = 1;
										while true do
											if D <= 2 then
												if D <= 1 then
													if D == 1 then
														U, r = g[3898373], g[10670481];
														D = 2;
													end;
												else
													if D == 2 then
														I = 1;
														D = 3;
													end;
												end;
											else
												if D <= 3 then
													if D == 3 then
														s = d[4];
														D = 4;
													end;
												else
													if D == 4 then
														while true do
															j = U[I];
															I = I + 1;
															y = j[1];
															local D = j[4875535];
															if D and D ~= s then
																s = D;
																d[4] = D;
																zm[E] = D;
															end;
															x = j[5];
															if y < 0 then
																y = -y;
																t = y % 65;
																R = ((y - t)) / 65;
																y = t;
																if R ~= s then
																	s = R;
																	d[4] = R;
																	zm[E] = R;
																end;
															end;
															if y <= 38 then
																if y <= 25 then
																	if y <= 11 then
																		if y <= 6 then
																			if y <= 5 then
																				if y <= 2 then
																					if y <= 1 then
																						if y == 1 then
																							v = j[2];
																							d[1] = nil;
																							d[2] = nil;
																							d[3] = nil;
																							e[B] = S;
																							return A[x], A[v];
																						else
																							zP(y);
																						end;
																					else
																						if y == 2 then
																							v = j[2];
																							P = j[3];
																							A[x] = A[v] ^ A[P];
																						else
																							zP(y);
																						end;
																					end;
																				else
																					if y <= 3 then
																						if y == 3 then
																							v = j[2];
																							P = j[3];
																							A[x] = A[v] + A[P];
																						else
																							zP(y);
																						end;
																					else
																						if y <= 4 then
																							if y == 4 then
																								v = j[2];
																								A[x] = not A[v];
																							else
																								zP(y);
																							end;
																						else
																							if y == 5 then
																								v = j[2];
																								P = j[3];
																								A[x] = A[v] > A[P];
																							else
																								zP(y);
																							end;
																						end;
																					end;
																				end;
																			else
																				if y == 6 then
																					v = j[2];
																					A[x] = r[v];
																				else
																					zP(y);
																				end;
																			end;
																		else
																			if y <= 9 then
																				if y <= 8 then
																					if y <= 7 then
																						if y == 7 then
																							A[x] = zk[V];
																						else
																							zP(y);
																						end;
																					else
																						if y == 8 then
																							v = j[2];
																							P = j[3];
																							A[x] = A[v] .. A[P];
																						else
																							zP(y);
																						end;
																					end;
																				else
																					if y == 9 then
																						v = j[2];
																						P = j[3];
																						R = gG(A[x]);
																						if R == nil then
																							zg(gM .. (Pn(A[x]) .. gH), 0);
																						end;
																						A[x] = R;
																						R = gG(A[v]);
																						if R == nil then
																							zg(gB .. (Pn(A[v]) .. gH), 0);
																						end;
																						A[v] = R;
																						R = gG(A[P]);
																						if R == nil then
																							zg(gk .. (Pn(A[P]) .. gH), 0);
																						end;
																						A[P] = R;
																					else
																						zP(y);
																					end;
																				end;
																			else
																				if y <= 10 then
																					if y == 10 then
																						v = j[2];
																						P = j[3];
																						A[x] = A[v] - A[P];
																					else
																						zP(y);
																					end;
																				else
																					if y == 11 then
																						A[x] = nil;
																					else
																						zP(y);
																					end;
																				end;
																			end;
																		end;
																	else
																		if y <= 12 then
																			if y == 12 then
																				v = j[2];
																				A[x] = A[v];
																			else
																				zP(y);
																			end;
																		else
																			if y <= 14 then
																				if y <= 13 then
																					if y == 13 then
																						v = j[2];
																						P = j[3];
																						F = j[4];
																						R = A[v];
																						if x ~= 0 then
																							A[x] = nil;
																						end;
																						if ga and (R == ga and ((A[P[1]] == nil or A[P[1]] == 1))) then
																							if not d[1] then
																								d[1] = ga(d[2]);
																							end;
																							if F == -1 then
																								A[x] = { [-15125997] = 1, d[1] };
																							elseif F == 2 then
																								A[x], A[x + 1] = d[1], nil;
																							elseif F == 1 then
																								A[x] = d[1];
																							end;
																						else
																							local g = zr[R];
																							local z = g == nil and not zI[R];
																							if z then
																								d[5] = ((d[5] or 0)) + 1;
																							end;
																							if F == -1 then
																								A[x] = zU(R(A[P[1]], A[P[2]]));
																							elseif F == 2 then
																								A[x], A[x + 1] = R(A[P[1]], A[P[2]]);
																							elseif F == 1 then
																								A[x] = R(A[P[1]], A[P[2]]);
																							else
																								R(A[P[1]], A[P[2]]);
																							end;
																							if z then
																								d[5] = d[5] - 1;
																							end;
																						end;
																					else
																						zP(y);
																					end;
																				else
																					if y == 14 then
																						v = j[2];
																						P = j[3];
																						F = j[4];
																						if A[F] ~= A[F] then
																							A[x] = false;
																						elseif A[F] > 0 then
																							A[x] = A[v] <= A[P];
																						else
																							A[x] = A[v] >= A[P];
																						end;
																					else
																						zP(y);
																					end;
																				end;
																			else
																				if y <= 23 then
																					if y <= 21 then
																						if y <= 17 then
																							if y <= 15 then
																								if y == 15 then
																									d[1] = nil;
																									d[2] = nil;
																									d[3] = nil;
																									e[B] = S;
																									return;
																								else
																									zP(y);
																								end;
																							else
																								if y <= 16 then
																									if y == 16 then
																										v = j[2];
																										if ga and not d[1] then
																											d[1] = ga(d[2]);
																										end;
																										R = d[1][r[v]];
																										if R == ga then
																											R = zk[gV];
																										elseif R == gZ then
																											R = zk[gF];
																										elseif R == ze then
																											R = zk[gw];
																										elseif R == zq then
																											R = zk[gO];
																										elseif R == zd then
																											R = zk[gs];
																										elseif R == zu then
																											R = zk[gD];
																										elseif R == zg then
																											R = zk[gb];
																										elseif R == zX then
																											R = zk[gT];
																										end;
																										A[x] = R;
																									else
																										zP(y);
																									end;
																								else
																									if y == 17 then
																										v = j[2];
																										P = j[3];
																										A[x] = A[v][P];
																									else
																										zP(y);
																									end;
																								end;
																							end;
																						else
																							if y <= 19 then
																								if y <= 18 then
																									if y == 18 then
																										v = j[2];
																										P = j[3];
																										A[x] = A[v] == A[P];
																									else
																										zP(y);
																									end;
																								else
																									if y == 19 then
																										v = j[2];
																										P = j[3];
																										if Pn(P) == gi then
																											for g = 1, #P, 1 do
																												A[x][(v + g) - 1] = A[P[g]];
																											end;
																										else
																											R = A[P];
																											for g = 1, R[-15125997], 1 do
																												A[x][(v + g) - 1] = R[g];
																											end;
																										end;
																									else
																										zP(y);
																									end;
																								end;
																							else
																								if y <= 20 then
																									if y == 20 then
																										v = j[2];
																										z[x][1] = A[v];
																									else
																										zP(y);
																									end;
																								else
																									if y == 21 then
																										v = j[2];
																										F = j[4];
																										R = A[v];
																										if x ~= 0 then
																											A[x] = nil;
																										end;
																										if ga and R == ga then
																											if not d[1] then
																												d[1] = ga(d[2]);
																											end;
																											if F == -1 then
																												A[x] = { [-15125997] = 1, d[1] };
																											elseif F == 2 then
																												A[x], A[x + 1] = d[1], nil;
																											elseif F == 1 then
																												A[x] = d[1];
																											end;
																										else
																											local g = zr[R];
																											local z = g == nil and not zI[R];
																											if z then
																												d[5] = ((d[5] or 0)) + 1;
																											end;
																											if F == -1 then
																												A[x] = zU(R());
																											elseif F == 2 then
																												A[x], A[x + 1] = R();
																											elseif F == 1 then
																												A[x] = R();
																											else
																												R();
																											end;
																											if z then
																												d[5] = d[5] - 1;
																											end;
																										end;
																									else
																										zP(y);
																									end;
																								end;
																							end;
																						end;
																					else
																						if y <= 22 then
																							if y == 22 then
																								v = j[2];
																								P = j[3];
																								F = j[4];
																								R = A[v];
																								if x ~= 0 then
																									A[x] = nil;
																								end;
																								if ga and (R == ga and ((A[P[1]] == nil or A[P[1]] == 1))) then
																									if not d[1] then
																										d[1] = ga(d[2]);
																									end;
																									if F == -1 then
																										A[x] = { [-15125997] = 1, d[1] };
																									elseif F == 2 then
																										A[x], A[x + 1] = d[1], nil;
																									elseif F == 1 then
																										A[x] = d[1];
																									end;
																								else
																									local g = zr[R];
																									local z = g == nil and not zI[R];
																									if z then
																										d[5] = ((d[5] or 0)) + 1;
																									end;
																									if F == -1 then
																										A[x] = zU(R(A[P[1]]));
																									elseif F == 2 then
																										A[x], A[x + 1] = R(A[P[1]]);
																									elseif F == 1 then
																										A[x] = R(A[P[1]]);
																									else
																										R(A[P[1]]);
																									end;
																									if z then
																										d[5] = d[5] - 1;
																									end;
																								end;
																							else
																								zP(y);
																							end;
																						else
																							if y == 23 then
																								v = j[2];
																								if ga and not d[1] then
																									d[1] = ga(d[2]);
																								end;
																								d[1][r[x]] = A[v];
																							else
																								zP(y);
																							end;
																						end;
																					end;
																				else
																					if y <= 24 then
																						if y == 24 then
																							v = j[2];
																							P = j[3];
																							A[x] = A[v] * A[P];
																						else
																							zP(y);
																						end;
																					else
																						if y == 25 then
																							A[x] = nil;
																							A[x] = {};
																						else
																							zP(y);
																						end;
																					end;
																				end;
																			end;
																		end;
																	end;
																else
																	if y <= 26 then
																		if y == 26 then
																			v = j[2];
																			P = j[3];
																			A[x][A[v]] = A[P];
																		else
																			zP(y);
																		end;
																	else
																		if y <= 34 then
																			if y <= 30 then
																				if y <= 28 then
																					if y <= 27 then
																						if y == 27 then
																							v = j[2];
																							A[x] = -A[v];
																						else
																							zP(y);
																						end;
																					else
																						if y == 28 then
																							v = j[2];
																							P = j[3];
																							A[x] = A[v] <= A[P];
																						else
																							zP(y);
																						end;
																					end;
																				else
																					if y <= 29 then
																						if y == 29 then
																							v = j[2];
																							R = ((g[14504425] or {}))[v];
																							local f = R[14136061];
																							t = {};
																							if f then
																								for g = 1, #f, 1 do
																									local d = f[g];
																									if d < 0 then
																										t[g] = z[-d];
																									else
																										t[g] = A[d];
																									end;
																								end;
																							end;
																							if ga and not d[1] then
																								d[1] = ga(d[2]);
																							end;
																							A[x] = zi(R, t, d[1]);
																						else
																							zP(y);
																						end;
																					else
																						if y == 30 then
																							R = A[x];
																							if ga and R == ga then
																								if not d[1] then
																									d[1] = ga(d[2]);
																								end;
																								local g = d[1];
																								d[1] = nil;
																								d[2] = nil;
																								d[3] = nil;
																								e[B] = S;
																								return g;
																							end;
																							if R == d[2] then
																								local z, d = zj(g);
																								A, f = z, d;
																								I = 1;
																							else
																								if zr[R] == nil and not zI[R] then
																									d[5] = ((d[5] or 0)) + 1;
																								end;
																								local g = zU(R());
																								d[1] = nil;
																								d[2] = nil;
																								d[3] = nil;
																								e[B] = S;
																								return gK(g, 1, g[-15125997]);
																							end;
																						else
																							zP(y);
																						end;
																					end;
																				end;
																			else
																				if y <= 31 then
																					if y == 31 then
																						A[x] = nil;
																					else
																						zP(y);
																					end;
																				else
																					if y <= 32 then
																						if y == 32 then
																							v = j[2];
																							R = A[v];
																							A[x] = nil;
																							A[x] = { R };
																						else
																							zP(y);
																						end;
																					else
																						if y <= 33 then
																							if y == 33 then
																								v = j[2];
																								A[x] = A[v][1];
																							else
																								zP(y);
																							end;
																						else
																							if y == 34 then
																								v = j[2];
																								P = j[3];
																								F = j[4];
																								A[x] = A[v] + A[P];
																								A[x] = A[x] - A[F];
																							else
																								zP(y);
																							end;
																						end;
																					end;
																				end;
																			end;
																		else
																			if y <= 35 then
																				if y == 35 then
																					I = x;
																				else
																					zP(y);
																				end;
																			else
																				if y <= 36 then
																					if y == 36 then
																						R = A[x];
																						t = Pn(R);
																						if t == gu or t == n or t == gC then
																							zg(gE .. (t .. gn), 2);
																						end;
																					else
																						zP(y);
																					end;
																				else
																					if y <= 37 then
																						if y == 37 then
																							v = j[2];
																							R = A[x];
																							A[x] = nil;
																							if R then
																								I = v;
																							end;
																						else
																							zP(y);
																						end;
																					else
																						if y == 38 then
																							v = j[2];
																							P = j[3];
																							A[x] = nil;
																						else
																							zP(y);
																						end;
																					end;
																				end;
																			end;
																		end;
																	end;
																end;
															else
																if y <= 39 then
																	if y == 39 then
																		v = j[2];
																		P = j[3];
																		F = j[4];
																		if P == 0 then
																			R = A[x] + 1;
																			A[x] = R;
																			if R <= A[v] then
																				I = F;
																			end;
																		else
																			R = A[x] + A[P];
																			A[x] = R;
																			if R ~= R then
 
																			elseif A[P] ~= A[P] then
 
																			elseif A[P] > 0 then
																				if R <= A[v] then
																					I = F;
																				end;
																			else
																				if R >= A[v] then
																					I = F;
																				end;
																			end;
																		end;
																	else
																		zP(y);
																	end;
																else
																	if y <= 41 then
																		if y <= 40 then
																			if y == 40 then
																				v = j[2];
																				P = j[3];
																				R = { [-15125997] = 0 };
																				for g, z in zY(v) do
																					R[-15125997] = R[-15125997] + 1;
																					R[R[-15125997]] = A[z];
																				end;
																				if P ~= 0 then
																					t = A[P];
																					for g = 1, t[-15125997], 1 do
																						R[-15125997] = R[-15125997] + 1;
																						R[R[-15125997]] = t[g];
																					end;
																				end;
																				A[x] = R;
																			else
																				zP(y);
																			end;
																		else
																			if y == 41 then
																				v = j[2];
																				R = A[x];
																				A[x] = nil;
																				if not R then
																					I = v;
																				end;
																			else
																				zP(y);
																			end;
																		end;
																	else
																		if y <= 55 then
																			if y <= 44 then
																				if y <= 43 then
																					if y <= 42 then
																						if y == 42 then
																							v = j[2];
																							if ga and not d[1] then
																								d[1] = ga(d[2]);
																							end;
																							A[x] = nil;
																							A[x] = d[1][r[v]];
																						else
																							zP(y);
																						end;
																					else
																						if y == 43 then
																							v = j[2];
																							R, t = A[x], A[v];
																							if ga and (R == ga and ((t[-15125997] == 0 or t[1] == nil or t[1] == 1))) then
																								if not d[1] then
																									d[1] = ga(d[2]);
																								end;
																								local g = d[1];
																								d[1] = nil;
																								d[2] = nil;
																								d[3] = nil;
																								e[B] = S;
																								return g;
																							end;
																							if R == d[2] then
																								local z, d = zj(g, gK(t, 1, t[-15125997]));
																								A, f = z, d;
																								I = 1;
																							else
																								if zr[R] == nil and not zI[R] then
																									d[5] = ((d[5] or 0)) + 1;
																								end;
																								local g = zU(R(gK(t, 1, t[-15125997])));
																								d[1] = nil;
																								d[2] = nil;
																								d[3] = nil;
																								e[B] = S;
																								return gK(g, 1, g[-15125997]);
																							end;
																						else
																							zP(y);
																						end;
																					end;
																				else
																					if y == 44 then
																						v = j[2];
																						A[x] = #A[v];
																					else
																						zP(y);
																					end;
																				end;
																			else
																				if y <= 53 then
																					if y <= 47 then
																						if y <= 45 then
																							if y == 45 then
																								d[1] = nil;
																								d[2] = nil;
																								d[3] = nil;
																								e[B] = S;
																								return A[x];
																							else
																								zP(y);
																							end;
																						else
																							if y <= 46 then
																								if y == 46 then
																									v = j[2];
																									P = j[3];
																									A[x] = A[v] ~= A[P];
																								else
																									zP(y);
																								end;
																							else
																								if y == 47 then
																									v = j[2];
																									P = j[3];
																									d[1] = nil;
																									d[2] = nil;
																									d[3] = nil;
																									e[B] = S;
																									return A[x], A[v], A[P];
																								else
																									zP(y);
																								end;
																							end;
																						end;
																					else
																						if y <= 50 then
																							if y <= 48 then
																								if y == 48 then
																									v = j[2];
																									P = j[3];
																									A[x] = A[v] < A[P];
																								else
																									zP(y);
																								end;
																							else
																								if y <= 49 then
																									if y == 49 then
																										v = j[2];
																										P = j[3];
																										A[x] = A[v] / A[P];
																									else
																										zP(y);
																									end;
																								else
																									if y == 50 then
																										v = j[2];
																										P = j[3];
																										F = j[4];
																										R = A[x];
																										t = A[v];
																										c = A[P];
																										local g, z;
																										if gl and R == gl then
																											g, z = gl(t, c);
																										elseif ga and (R == ga and ((t == nil or t == 1))) then
																											if not d[1] then
																												d[1] = ga(d[2]);
																											end;
																											g, z = d[1], nil;
																										else
																											local A = zr[R];
																											local f = A == nil and not zI[R];
																											local S;
																											if A ~= nil then
																												S = e[k] or 0;
																												e[k] = S + 2;
																												if e[k] > 1000000 then
																													zg(gN, 2);
																												end;
																											end;
																											if f then
																												d[5] = ((d[5] or 0)) + 1;
																											end;
																											g, z = R(t, c);
																											if f then
																												d[5] = d[5] - 1;
																											end;
																											if S then
																												e[k] = S;
																											end;
																										end;
																										if g == nil then
																											I = F[1];
																										else
																											A[P] = g;
																											R = F[2];
																											if R < 0 then
																												A[-R] = { g };
																											else
																												A[R] = g;
																											end;
																											R = F[3];
																											if R < 0 then
																												A[-R] = { z };
																											else
																												A[R] = z;
																											end;
																											if F[4] ~= 0 then
																												I = F[4];
																											end;
																										end;
																									else
																										zP(y);
																									end;
																								end;
																							end;
																						else
																							if y <= 52 then
																								if y <= 51 then
																									if y == 51 then
																										v = j[2];
																										P = j[3];
																										F = j[4];
																										R = A[v];
																										if x ~= 0 then
																											A[x] = nil;
																										end;
																										if ga and (R == ga and ((A[P[1]] == nil or A[P[1]] == 1))) then
																											if not d[1] then
																												d[1] = ga(d[2]);
																											end;
																											if F == -1 then
																												A[x] = { [-15125997] = 1, d[1] };
																											elseif F == 2 then
																												A[x], A[x + 1] = d[1], nil;
																											elseif F == 1 then
																												A[x] = d[1];
																											end;
																										else
																											local g = zr[R];
																											local z = g == nil and not zI[R];
																											if z then
																												d[5] = ((d[5] or 0)) + 1;
																											end;
																											if F == -1 then
																												A[x] = zU(R(A[P[1]], A[P[2]], A[P[3]]));
																											elseif F == 2 then
																												A[x], A[x + 1] = R(A[P[1]], A[P[2]], A[P[3]]);
																											elseif F == 1 then
																												A[x] = R(A[P[1]], A[P[2]], A[P[3]]);
																											else
																												R(A[P[1]], A[P[2]], A[P[3]]);
																											end;
																											if z then
																												d[5] = d[5] - 1;
																											end;
																										end;
																									else
																										zP(y);
																									end;
																								else
																									if y == 52 then
																										v = j[2];
																										P = j[3];
																										A[x] = A[v] % A[P];
																									else
																										zP(y);
																									end;
																								end;
																							else
																								if y == 53 then
																									v = j[2];
																									A[x] = z[v][1];
																								else
																									zP(y);
																								end;
																							end;
																						end;
																					end;
																				else
																					if y <= 54 then
																						if y == 54 then
																							for g = 1, #x, 1 do
																								A[x[g]] = nil;
																							end;
																						else
																							zP(y);
																						end;
																					else
																						if y == 55 then
																							v = j[2];
																							R = A[x];
																							if ga and (R == ga and ((A[v[1]] == nil or A[v[1]] == 1))) then
																								if not d[1] then
																									d[1] = ga(d[2]);
																								end;
																								local g = d[1];
																								d[1] = nil;
																								d[2] = nil;
																								d[3] = nil;
																								e[B] = S;
																								return g;
																							end;
																							if R == d[2] then
																								local z, d = zj(g, A[v[1]], A[v[2]]);
																								A, f = z, d;
																								I = 1;
																							else
																								if zr[R] == nil and not zI[R] then
																									d[5] = ((d[5] or 0)) + 1;
																								end;
																								local g = zU(R(A[v[1]], A[v[2]]));
																								d[1] = nil;
																								d[2] = nil;
																								d[3] = nil;
																								e[B] = S;
																								return gK(g, 1, g[-15125997]);
																							end;
																						else
																							zP(y);
																						end;
																					end;
																				end;
																			end;
																		else
																			if y <= 56 then
																				if y == 56 then
																					v = j[2];
																					P = j[3];
																					if x ~= v and x ~= P then
																						A[x] = nil;
																					end;
																					A[x] = A[v][A[P]];
																				else
																					zP(y);
																				end;
																			else
																				if y <= 60 then
																					if y <= 58 then
																						if y <= 57 then
																							if y == 57 then
																								R = A[x];
																								d[1] = nil;
																								d[2] = nil;
																								d[3] = nil;
																								e[B] = S;
																								return gK(R, 1, R[-15125997]);
																							else
																								zP(y);
																							end;
																						else
																							if y == 58 then
																								v = j[2];
																								R = A[x];
																								if ga and (R == ga and ((A[v[1]] == nil or A[v[1]] == 1))) then
																									if not d[1] then
																										d[1] = ga(d[2]);
																									end;
																									local g = d[1];
																									d[1] = nil;
																									d[2] = nil;
																									d[3] = nil;
																									e[B] = S;
																									return g;
																								end;
																								if R == d[2] then
																									local z, d = zj(g, A[v[1]]);
																									A, f = z, d;
																									I = 1;
																								else
																									if zr[R] == nil and not zI[R] then
																										d[5] = ((d[5] or 0)) + 1;
																									end;
																									local g = zU(R(A[v[1]]));
																									d[1] = nil;
																									d[2] = nil;
																									d[3] = nil;
																									e[B] = S;
																									return gK(g, 1, g[-15125997]);
																								end;
																							else
																								zP(y);
																							end;
																						end;
																					else
																						if y <= 59 then
																							if y == 59 then
																								v = j[2];
																								P = j[3];
																								R = A[x];
																								if R == nil then
																									t = A[v];
																									c = A[P];
																									if Pn(t) == gi or Pn(t) == n or Pn(t) == gW then
																										zg(gp .. (c .. (go .. Pn(t))), 2);
																									end;
																								end;
																							else
																								zP(y);
																							end;
																						else
																							if y == 60 then
																								v = j[2];
																								P = j[3];
																								F = j[4];
																								R, t = A[v], A[P];
																								if x ~= 0 then
																									A[x] = nil;
																								end;
																								if ga and (R == ga and ((t[-15125997] == 0 or t[1] == nil or t[1] == 1))) then
																									if not d[1] then
																										d[1] = ga(d[2]);
																									end;
																									if F == -1 then
																										A[x] = { [-15125997] = 1, d[1] };
																									elseif F == 1 then
																										A[x] = d[1];
																									end;
																								else
																									local g = zr[R] == nil and not zI[R];
																									local z, f;
																									if zr[R] ~= nil then
																										z = e[k] or 0;
																										f = t[-15125997];
																										e[k] = z + f;
																										if e[k] > 1000000 then
																											zg(gN, 2);
																										end;
																									end;
																									if g then
																										d[5] = ((d[5] or 0)) + 1;
																									end;
																									if F == -1 then
																										A[x] = zU(R(gK(t, 1, t[-15125997])));
																									elseif F == 1 then
																										A[x] = R(gK(t, 1, t[-15125997]));
																									else
																										R(gK(t, 1, t[-15125997]));
																									end;
																									if g then
																										d[5] = d[5] - 1;
																									end;
																									if z then
																										e[k] = z;
																									end;
																								end;
																							else
																								zP(y);
																							end;
																						end;
																					end;
																				else
																					if y <= 62 then
																						if y <= 61 then
																							if y == 61 then
																								v = j[2];
																								R = A[x];
																								if ga and (R == ga and ((A[v[1]] == nil or A[v[1]] == 1))) then
																									if not d[1] then
																										d[1] = ga(d[2]);
																									end;
																									local g = d[1];
																									d[1] = nil;
																									d[2] = nil;
																									d[3] = nil;
																									e[B] = S;
																									return g;
																								end;
																								if R == d[2] then
																									local z, d = zj(g, A[v[1]], A[v[2]], A[v[3]]);
																									A, f = z, d;
																									I = 1;
																								else
																									if zr[R] == nil and not zI[R] then
																										d[5] = ((d[5] or 0)) + 1;
																									end;
																									local g = zU(R(A[v[1]], A[v[2]], A[v[3]]));
																									d[1] = nil;
																									d[2] = nil;
																									d[3] = nil;
																									e[B] = S;
																									return gK(g, 1, g[-15125997]);
																								end;
																							else
																								zP(y);
																							end;
																						else
																							if y == 62 then
																								v = j[2];
																								P = j[3];
																								A[x] = A[v] >= A[P];
																							else
																								zP(y);
																							end;
																						end;
																					else
																						if y <= 63 then
																							if y == 63 then
																								v = j[2];
																								A[x][1] = A[v];
																							else
																								zP(y);
																							end;
																						else
																							if y == 64 then
																								A[x] = f;
																							else
																								zP(y);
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
														D = 0;
													end;
												end;
											end;
											if D == 0 then
												break;
											end;
										end;
									end;
									local zE;
									local zn;
									local zN = 1;
									while true do
										if zN <= 22 then
											if zN <= 11 then
												if zN <= 5 then
													if zN <= 2 then
														if zN <= 1 then
															if zN == 1 then
																v = f;
																zN = 2;
															end;
														else
															if zN == 2 then
																P, V, F, R, t, c, s, D, b, B, k, i, C, E, n, N, p, o, a, K, l, gg, gz, gY, gd, gu, gX, gA, gf, gq, ge, gJ, gL, gS, gh, gU, gr, gI, gj, gy, gx, gv, gQ, gm, gP, gV, gF, gw, gR, gO, gt, gc, gs, gD, gb, gT, gM, gH, gB, gk, gi, gC, gE, gn, gN, gW, gp, go = v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11], v[12], v[13], v[14], v[15], v[16], v[17], v[18], v[19], v[20], v[21], v[22], v[23], v[24], v[25], v[26], v[27], v[28], v[29], v[30], v[31], v[32], v[33], v[34], v[35], v[36], v[37], v[38], v[39], v[40], v[41], v[42], v[43], v[44], v[45], v[46], v[47], v[48], v[49], v[50], v[51], v[52], v[53], v[54], v[55], v[56], v[57], v[58], v[59], v[60], v[61], v[62], v[63], v[64], v[65], v[66], v[67], v[68];
																zN = 3;
															end;
														end;
													else
														if zN <= 3 then
															if zN == 3 then
																ga, gZ = z, A;
																zN = 4;
															end;
														else
															if zN <= 4 then
																if zN == 4 then
																	gK = e or yX[P];
																	zN = 5;
																end;
															else
																if zN == 5 then
																	gl = X;
																	zN = 6;
																end;
															end;
														end;
													end;
												else
													if zN <= 8 then
														if zN <= 6 then
															if zN == 6 then
																gG, zg = x, S;
																zN = 7;
															end;
														else
															if zN <= 7 then
																if zN == 7 then
																	zz, zY = I, Z;
																	zN = 8;
																end;
															else
																if zN == 8 then
																	zd, zu = Q, hi;
																	zN = 9;
																end;
															end;
														end;
													else
														if zN <= 9 then
															if zN == 9 then
																zX = Y;
																zN = 10;
															end;
														else
															if zN <= 10 then
																if zN == 10 then
																	zA = oh;
																	zN = 11;
																end;
															else
																if zN == 11 then
																	zf = yX and yX[V];
																	zN = 12;
																end;
															end;
														end;
													end;
												end;
											else
												if zN <= 16 then
													if zN <= 13 then
														if zN <= 12 then
															if zN == 12 then
																zq = O;
																zN = 13;
															end;
														else
															if zN == 13 then
																ze = q or m;
																zN = 14;
															end;
														end;
													else
														if zN <= 14 then
															if zN == 14 then
																zJ = L and L[F];
																zN = 15;
															end;
														else
															if zN <= 15 then
																if zN == 15 then
																	zL = yX[R];
																	zN = 16;
																end;
															else
																if zN == 16 then
																	zS = zq and zq[t];
																	zN = 17;
																end;
															end;
														end;
													end;
												else
													if zN <= 19 then
														if zN <= 17 then
															if zN == 17 then
																zh = zq and zq[c];
																zN = 18;
															end;
														else
															if zN <= 18 then
																if zN == 18 then
																	zr = r({}, { [D] = b });
																	zN = 19;
																end;
															else
																if zN == 19 then
																	zI = {};
																	zN = 20;
																end;
															end;
														end;
													else
														if zN <= 20 then
															if zN == 20 then
																zy = { [B] = 0, [k] = 0 };
																zN = 21;
															end;
														else
															if zN <= 21 then
																if zN == 21 then
																	zx = r({}, { [D] = b });
																	zN = 22;
																end;
															else
																if zN == 22 then
																	zv = ga and ga(1) or d or W;
																	zN = 23;
																end;
															end;
														end;
													end;
												end;
											end;
										else
											if zN <= 33 then
												if zN <= 27 then
													if zN <= 24 then
														if zN <= 23 then
															if zN == 23 then
																zQ = (zS and zS(1, i)) or C;
																zN = 24;
															end;
														else
															if zN == 24 then
																__Prometheus0x5b_line_state = { [E] = 1 };
																zN = 25;
															end;
														end;
													else
														if zN <= 25 then
															if zN == 25 then
																zm = __Prometheus0x5b_line_state;
																zN = 26;
															end;
														else
															if zN <= 26 then
																if zN == 26 then
																	__Prometheus0x5b_map_error = function(g)
																			local z;
																			local d;
																			local A = yX.unpack or nb;
																			local function f(...)
																				return { n = u("#", ...), ... };
																			end;
																			local function e(z, A)
																				if 46951.5 > z then
																					if 12293 > z then
																						if z == 3117 then
																							A = g:gsub(N, p, 1);
																							return 81590, A;
																						end;
																					else
																						if z == 21469 then
																							d = f(zQ .. (o .. (zm[E] .. (a .. (oh(zm[K]) .. (l .. A))))));
																							return nil, A;
																						end;
																					end;
																				else
																					if z < 77012 then
																						if z == 72434 then
																							if Pn(g) ~= n then
																								d = f(g);
																								return nil, A;
																							end;
																							return 3117, A;
																						end;
																					else
																						if z == 81590 then
																							if A == g then
																								d = f(g);
																								return nil, A;
																							end;
																							return 21469, A;
																						end;
																					end;
																				end;
																			end;
																			local S = 72434;
																			while S do
																				S, z = e(S, z);
																			end;
																			if d then
																				return A(d, 1, d.n);
																			end;
																		end;
																	zN = 27;
																end;
															else
																if zN == 27 then
																	zk = {
																			[gV] = zO,
																			[gF] = zt,
																			[gw] = zc,
																			[gR] = zc,
																			[gO] = r({ [t] = zH, [c] = zB, [gt] = zH }, { [gc] = zq }),
																			[gs] = zb,
																			[gD] = zT,
																			[gb] = zs,
																			[gT] = zD,
																			[V] = zR,
																		};
																	zN = 28;
																end;
															end;
														end;
													end;
												else
													if zN <= 30 then
														if zN <= 28 then
															if zN == 28 then
																zI[zk[gV]] = true;
																zN = 29;
															end;
														else
															if zN <= 29 then
																if zN == 29 then
																	zI[zk[gF]] = true;
																	zN = 30;
																end;
															else
																if zN == 30 then
																	zI[zk[gw]] = true;
																	zN = 31;
																end;
															end;
														end;
													else
														if zN <= 31 then
															if zN == 31 then
																zI[zk[gR]] = true;
																zN = 32;
															end;
														else
															if zN <= 32 then
																if zN == 32 then
																	zI[zk[gs]] = true;
																	zN = 33;
																end;
															else
																if zN == 33 then
																	zI[zk[gD]] = true;
																	zN = 34;
																end;
															end;
														end;
													end;
												end;
											else
												if zN <= 39 then
													if zN <= 36 then
														if zN <= 34 then
															if zN == 34 then
																zI[zk[gb]] = true;
																zN = 35;
															end;
														else
															if zN <= 35 then
																if zN == 35 then
																	zI[zk[gT]] = true;
																	zN = 36;
																end;
															else
																if zN == 36 then
																	zI[zk[V]] = true;
																	zN = 37;
																end;
															end;
														end;
													else
														if zN <= 37 then
															if zN == 37 then
																zI[zk[gO]] = true;
																zN = 38;
															end;
														else
															if zN <= 38 then
																if zN == 38 then
																	zI[zk[gO][t]] = true;
																	zN = 39;
																end;
															else
																if zN == 39 then
																	zI[zk[gO][c]] = true;
																	zN = 40;
																end;
															end;
														end;
													end;
												else
													if zN <= 42 then
														if zN <= 40 then
															if zN == 40 then
																zI[zk[gO][gt]] = true;
																zN = 41;
															end;
														else
															if zN <= 41 then
																if zN == 41 then
																	zj = function(g, ...)
																			local z;
																			local d;
																			local A;
																			local f;
																			local e;
																			local S = yX.unpack or nb;
																			local function U(...)
																				return { n = u("#", ...), ... };
																			end;
																			local function r(z, d, A, f, S, ...)
																				if z < 77552.5 then
																					if 57384 > z then
																						if z == 46038 then
																							if not g[2740438] and A <= 3 then
																								f = zL and zL(g[14437437] or 0) or {};
																								if A == 0 then
																									e = U(f);
																									return nil, d, A, f, S, ...;
																								end;
																								local z, r, I = ...;
																								local j = d[1];
																								if j < 0 then
																									f[-j] = { z };
																								else
																									f[j] = z;
																								end;
																								if A >= 2 then
																									local g = d[2];
																									if g < 0 then
																										f[-g] = { r };
																									else
																										f[g] = r;
																									end;
																								end;
																								if A == 3 then
																									local g = d[3];
																									if g < 0 then
																										f[-g] = { I };
																									else
																										f[g] = I;
																									end;
																								end;
																							else
																								local z = zU(...);
																								f = zL and zL(g[14437437] or 0) or {};
																								for g = 1, A, 1 do
																									local A = d[g];
																									local e = z[g];
																									if A < 0 then
																										f[-A] = { e };
																									else
																										f[A] = e;
																									end;
																								end;
																								S = { [-15125997] = 0 };
																								if g[2740438] then
																									local g = A + 1;
																									if z[-15125997] > A then
																										S[-15125997] = z[-15125997] - A;
																									end;
																									for d = 1, S[-15125997], 1 do
																										S[d] = z[(g + d) - 1];
																									end;
																								end;
																								z = nil;
																							end;
																							return 95306, d, A, f, S, ...;
																						end;
																					else
																						if z == 68730 then
																							d = g[14467841];
																							return 86375, d, A, f, S, ...;
																						end;
																					end;
																				else
																					if z < 90840.5 then
																						if z == 86375 then
																							A = d and #d or 0;
																							return 46038, d, A, f, S, ...;
																						end;
																					else
																						if z == 95306 then
																							e = U(f, S);
																							return nil, d, A, f, S, ...;
																						end;
																					end;
																				end;
																			end;
																			local I = 68730;
																			while I do
																				I, z, d, A, f = r(I, z, d, A, f, ...);
																			end;
																			if e then
																				return S(e, 1, e.n);
																			end;
																		end;
																	zN = 42;
																end;
															else
																if zN == 42 then
																	zi = function(g, z, d)
																			local A;
																			local f;
																			local e = yX.unpack or nb;
																			local function S(...)
																				return { n = u("#", ...), ... };
																			end;
																			local function U(e)
																				if 76559.5 > e then
																					if e == 59707 then
																						zr[A] = g;
																						return 97869;
																					end;
																				else
																					if e > 95640.5 then
																						if e == 97869 then
																							f = S(A);
																							return nil;
																						end;
																					else
																						if e == 93412 then
																							if ga and gZ then
																								A = function(...)
																										local d;
																										local f;
																										local e;
																										local S, U;
																										local r;
																										local I = yX.unpack or nb;
																										local function j(...)
																											return { n = u("#", ...), ... };
																										end;
																										local function y(d, f, e, S, U, I, ...)
																											if d > 53068 then
																												if d < 64253 then
																													if 54784.5 > d then
																														if d == 54659 then
																															r = j(zC(g, z, S, U, I, f, e));
																															return nil, f, e, S, U, I, ...;
																														end;
																													else
																														if d > 58026 then
																															if d == 61142 then
																																S = f[e + 1];
																																return 51477, f, e, S, U, I, ...;
																															end;
																														else
																															if d == 54910 then
																																e = f[B];
																																return 61142, f, e, S, U, I, ...;
																															end;
																														end;
																													end;
																												else
																													if d > 72857 then
																														if d < 88787 then
																															if d == 78350 then
																																U, I = zj(g, ...);
																																return 54659, f, e, S, U, I, ...;
																															end;
																														else
																															if d == 99224 then
																																f = zV();
																																return 54910, f, e, S, U, I, ...;
																															end;
																														end;
																													else
																														if d == 67364 then
																															f[B] = e + 1;
																															return 78350, f, e, S, U, I, ...;
																														end;
																													end;
																												end;
																											else
																												if d < 41844 then
																													if d < 36128 then
																														if d == 34879 then
																															S[2] = A;
																															return 42561, f, e, S, U, I, ...;
																														end;
																													else
																														if d < 39418 then
																															if d == 37377 then
																																S[4] = nil;
																																return 42229, f, e, S, U, I, ...;
																															end;
																														else
																															if d == 41459 then
																																S[1] = false;
																																return 34879, f, e, S, U, I, ...;
																															end;
																														end;
																													end;
																												else
																													if d > 42395 then
																														if 47019 > d then
																															if d == 42561 then
																																S[3] = g;
																																return 37377, f, e, S, U, I, ...;
																															end;
																														else
																															if d == 51477 then
																																if not S then
																																	S = {};
																																	f[e + 1] = S;
																																end;
																																return 41459, f, e, S, U, I, ...;
																															end;
																														end;
																													else
																														if d == 42229 then
																															S[5] = nil;
																															return 67364, f, e, S, U, I, ...;
																														end;
																													end;
																												end;
																											end;
																										end;
																										local x = 99224;
																										while x do
																											x, d, f, e, S, U = y(x, d, f, e, S, U, ...);
																										end;
																										if r then
																											return I(r, 1, r.n);
																										end;
																									end;
																								if d ~= zv then
																									gZ(A, d);
																								end;
																							else
																								A = function(...)
																										local f;
																										local e;
																										local S;
																										local U, r;
																										local I;
																										local j = yX.unpack or nb;
																										local function y(...)
																											return { n = u("#", ...), ... };
																										end;
																										local function x(f, e, S, U, r, j, ...)
																											if f > 60582.5 then
																												if f > 79488.5 then
																													if f < 84166.5 then
																														if f == 80464 then
																															e[B] = S + 1;
																															return 63543, e, S, U, r, j, ...;
																														end;
																													else
																														if f > 90423.5 then
																															if f == 92978 then
																																S = e[B];
																																return 30331, e, S, U, r, j, ...;
																															end;
																														else
																															if f == 87869 then
																																U[3] = g;
																																return 6400, e, S, U, r, j, ...;
																															end;
																														end;
																													end;
																												else
																													if f > 70701 then
																														if f < 78186 then
																															if f == 77859 then
																																if not U then
																																	U = {};
																																	e[S + 1] = U;
																																end;
																																return 53045, e, S, U, r, j, ...;
																															end;
																														else
																															if f == 78513 then
																																U[2] = A;
																																return 87869, e, S, U, r, j, ...;
																															end;
																														end;
																													else
																														if f == 63543 then
																															r, j = zj(g, ...);
																															return 57622, e, S, U, r, j, ...;
																														end;
																													end;
																												end;
																											else
																												if f > 42466.5 then
																													if f < 52389.5 then
																														if f == 51734 then
																															U[5] = nil;
																															return 80464, e, S, U, r, j, ...;
																														end;
																													else
																														if f > 55333.5 then
																															if f == 57622 then
																																I = y(zC(g, z, U, r, j, e, S));
																																return nil, e, S, U, r, j, ...;
																															end;
																														else
																															if f == 53045 then
																																U[1] = d;
																																return 78513, e, S, U, r, j, ...;
																															end;
																														end;
																													end;
																												else
																													if f < 18365.5 then
																														if f == 6400 then
																															U[4] = nil;
																															return 51734, e, S, U, r, j, ...;
																														end;
																													else
																														if f > 31765 then
																															if f == 33199 then
																																e = zV();
																																return 92978, e, S, U, r, j, ...;
																															end;
																														else
																															if f == 30331 then
																																U = e[S + 1];
																																return 77859, e, S, U, r, j, ...;
																															end;
																														end;
																													end;
																												end;
																											end;
																										end;
																										local v = 33199;
																										while v do
																											v, f, e, S, U, r = x(v, f, e, S, U, r, ...);
																										end;
																										if I then
																											return j(I, 1, I.n);
																										end;
																									end;
																							end;
																							return 59707;
																						end;
																					end;
																				end;
																			end;
																			local r = 93412;
																			while r do
																				r = U(r);
																			end;
																			if f then
																				return e(f, 1, f.n);
																			end;
																		end;
																	zN = 43;
																end;
															end;
														end;
													else
														if zN <= 43 then
															if zN == 43 then
																zE = ga and ga(1) or d or W;
																zN = 44;
															end;
														else
															if zN <= 44 then
																if zN == 44 then
																	zn = zi(g[1], {}, zE);
																	zN = 45;
																end;
															else
																if zN == 45 then
																	return zn(...);
																end;
															end;
														end;
													end;
												end;
											end;
										end;
										if zN == 0 then
											break;
										end;
									end;
								end))(v({
									{
										{
											27,
											0xa,
											4,
											1,
										},
										{ 0X1F, 1, 0XF },
										{ 0x8, 0X5, false },
										{ 26, 71, 0x13 },
										{ 34, 9653459, 1 },
										{
											0x15,
											0xa2d191,
											30,
											0x1,
										},
										{
											0X1B,
											0x5,
											2,
											1,
										},
										{ 0X21, 5, 0x3 },
										{ 0x11, 4, 1 },
										{ 0X1C, 2, 0X8 },
										{ 26, 1, 1 },
										{ 21, 14437437, 6 },
										{ 33, 2, 7 },
										{ 32, 4, 41 },
										{ 0X8, 0X4, true },
										{ 34, 14437437, 15 },
										{
											29,
											0x3,
											0X1,
											0X1,
										},
										{ 0X11, 5, 0x1 },
										{ 0X8, 2, 2 },
										{ 9, 1, 0x1 },
										{
											0x15,
											0xdcc301,
											0X12,
											0X1,
										},
										{ 0x1A, 0x21, 11 },
										{
											0Xe,
											0x3,
											0X18,
											0x1,
										},
										{
											0Xe,
											6,
											27,
											0x1,
										},
										{ 0x8, 7, A[d(z(2896), 10583397496586)] },
										{ 7, 2, 0X4 },
										{
											27,
											0X2,
											0Xd,
											1,
										},
										{
											21,
											14136061,
											0XA,
											1,
										},
										{ 4, 1, 0X5 },
										{ 0x5, 0X5, 0x13 },
										{ 0X8, 11, A[d(z(2869), 0x18A7618652dC)] },
										{ 17, 2, 7 },
										{ 0X1A, 6, 4 },
										{ 0x8, 10, A[d(z(0XB2B), 33659298898779)] },
										{ 24, 0x2, 5 },
										{ 26, 4, 2 },
									},
									{
										{ 1, 0X5, 7 },
										{ 0x1A, 0X49, 0X15 },
										{ 33, 3, 0X2 },
										{ 0x7, 1, 0x5 },
										{
											27,
											6,
											20,
											1,
										},
										{ 7, 0X3, 9 },
										{
											35,
											0X1,
											21,
											0x1,
										},
										{ 0x18, 0X7, 0x34 },
										{ 13, 0X1, 0Xb },
										{
											27,
											0XB,
											0X1f,
											1,
										},
										{ 30, 2, 0x1 },
										{ 0x18, 0x1, 65 },
										{ 0X1a, 0XE, 5 },
										{ 0X17, 3, 5 },
										{ 0X21, 4, 13 },
										{ 1, 0X7, 3 },
										{ 26, 39, 0XC },
										{ 8, 0XD, A[d(z(0Xb3b), 0x1350b60d5EE)] },
										{ 0x13, 0X2, 0X1 },
										{ 26, 32, 10 },
										{ 8, 8, A[d(z(2883), 0x1ED62466C581)] },
										{ 0X8, 3, 1 },
										{
											16,
											1,
											33,
											1,
										},
										{ 0x18, 0X5, 58 },
										{
											0xB,
											1,
											0x22,
											0X1,
										},
										{ 0x9, 0x4, 0x1 },
										{ 1, 0X3, 0X10 },
										{ 0X18, 0X4, 58 },
										{ 26, 0X14, 0X6 },
										{
											27,
											1,
											12,
											1,
										},
										{
											0X1b,
											9,
											36,
											0x1,
										},
										{
											0X1b,
											4,
											0X7,
											1,
										},
										{ 26, 69, 17 },
										{ 26, 0x16, 7 },
										{ 29, 0x1, 16 },
										{
											0Xe,
											4,
											19,
											0X1,
										},
									},
									{
										{
											0X1b,
											3,
											0X1c,
											1,
										},
										{
											0X3,
											0x1,
											37,
											1,
										},
										{
											0x22,
											0xA2D191,
											0X8,
											1,
										},
										{
											0x22,
											8732370,
											0xE,
											0x1,
										},
										{ 0X13, 1, 0 },
										{ 0x17, 0X2, 5 },
										{ 0x9, 3, 2 },
										{
											14,
											0X5,
											0X20,
											0X1,
										},
										{
											34,
											0Xdd51E9,
											0x23,
											0x1,
										},
										{ 1, 4, 8 },
										{ 0x22, 2740438, true },
										{ 24, 6, 27 },
										{
											27,
											8,
											0x6,
											1,
										},
										{ 0X1C, 1, 14 },
										{ 0x24, 0x1, 0x9 },
										{ 8, 9, A[d(z(2857), 0X40E0d9fF73A)] },
										{
											0X3,
											2,
											0x16,
											0X1,
										},
										{ 0x5, 1, 18 },
										{ 0x11, 0X3, 0x2 },
										{
											0x1d,
											0X8,
											0x19,
											0X1,
										},
										{ 24, 0x3, 16 },
										{ 32, 1, 0x2f },
										{ 29, 0X2, 5 },
										{ 0xE, 0x1, 0X52 },
										{ 0X16, 0x2, 2 },
										{
											29,
											0X4,
											0X9,
											0x1,
										},
										{
											29,
											7,
											5,
											1,
										},
										{ 0X16, 0X1, 4 },
										{ 8, 0x1, 60 },
										{ 0x14, 0X1, 0X8 },
										{ 9, 2, 0X1 },
										{ 0x8, 0xc, 0xf },
										{
											29,
											0X5,
											23,
											1,
										},
										{ 0XD, 0X2, 0xE },
										{ 0x2, 0X2, 4 },
									},
									{
										{ 0x12, 1, 0x1 },
										{ 0X2, 0x1, 0X5 },
										{ 34, 3898373, A[d(z(0xB45), 18100185436026)] },
										{ 0x1, 0X6, 0x7 },
										{ 0X20, 2, 0x2f },
										{ 33, 1, 1 },
										{ 21, 9653459, 17 },
										{
											25,
											1,
											0X11,
											1,
										},
										{ 1, 2, 0X5 },
										{ 23, 0X4, 0x1 },
										{ 0x20, 3, 16 },
										{ 0X13, 4, -0X1 },
										{ 1, 1, 0x41 },
										{ 0X17, 1, 0X6 },
										{
											0X1d,
											6,
											3,
											1,
										},
										{ 26, 47, 0xE },
										{ 0XE, 0x2, 0x7 },
										{
											27,
											7,
											0xF,
											0x1,
										},
										{
											0XE,
											8,
											0x10,
											0X1,
										},
										{
											21,
											0x853ED2,
											0x1D,
											1,
										},
										{
											14,
											7,
											0x1a,
											0x1,
										},
										{ 0X13, 3, 0 },
										{ 37, 1, 4 },
										{ 0x14, 2, 10 },
										{ 0x4, 2, 0X8 },
										{ 30, 1, 2 },
										{ 17, 1, 1 },
										{ 0X8, 14, 18 },
										{ 8, 6, A[d(z(2882), 0x121eF5c5B59C)] },
										{ 0XC, 1, 0xe },
										{ 0x6, 1, 4 },
										{ 0x1a, 0x5, 3 },
										{ 0x15, 0X3B7C05, A[d(z(0xB41), 23361768234072)] },
										{ 11, 2, 0XA50530 },
										{ 0xa, 1, 0xa },
									},
								}, 37, 11), H, H() or _ENV, w, nb or yX[A[d(z(2839), 0x1a6A87aEA7D0)]], G, J, M, u, T, { [1] = u(A[d(z(2836), 0X1a8bA78FE157)], ...), ... }, WH, ...);
							end;
						end;
					end;
				end;
			end;
			if P == 0 then
				break;
			end;
		end;
	end, a = function(z)
		return function(d)
			setfenv(z[g], setmetatable(d, { __index = _G }));
			return function(...)
				return z[g](...);
			end;
		end;
	end }):a())({
	W = _G,
	Y = assert,
	L = coroutine,
	O = debug,
	G = error,
	H = getfenv,
	J = getmetatable,
	Z = ipairs,
	m = load,
	q = loadstring,
	h = math,
	T = newproxy,
	X = next,
	Q = pcall,
	u = select,
	w = setfenv,
	M = setmetatable,
	DU = string,
	yX = table,
	WH = tonumber,
	oh = tostring,
	Pn = type,
	nb = unpack,
	hi = xpcall,
}))(...);