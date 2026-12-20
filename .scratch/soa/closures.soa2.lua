-- obfuscated by Prometheus0x5b
local D = newproxy();
return ((({ [D] = function(...)
		local D;
		local function P(P)
			local z;
			local R = I.unpack or vj;
			local function e(...)
				return { n = u("#", ...), ... };
			end;
			local function r(R)
				if R == 0X127D4 then
					z = e(D[P + 0x237d]);
					return nil;
				end;
			end;
			local x = 0X127d4;
			while x do
				x = r(x);
			end;
			if z then
				return R(z, 0X1, z.n);
			end;
		end;
		local z, R;
		local e;
		local r;
		local x;
		local p;
		local l;
		local t;
		local function A(D)
			local P;
			local z = I.unpack or vj;
			local function R(...)
				return { n = u("#", ...), ... };
			end;
			local function e(z)
				if z == 0X1422d then
					P = R(((D * 0x19660d + 1013904223)) % 0X100000000);
					return nil;
				end;
			end;
			local r = 82477;
			while r do
				r = e(r);
			end;
			if P then
				return z(P, 0x1, P.n);
			end;
		end;
		local function U(D, P, z)
			local R;
			local e;
			local r;
			local x = I.unpack or vj;
			local function l(...)
				return { n = u("#", ...), ... };
			end;
			local function t(R, e, x)
				if R > 38161 then
					if R > 643095e-1 then
						if R == 0x10188 then
							for D = 0x1, 0X7, 0X1 do
								e = A(e);
								x[D] = e;
							end;
							return 0xf4e3, e, x;
						end;
					else
						if R == 62691 then
							r = l({
									((x[0X1] % 0x40000)) * 0x2 + 1,
									x[2] % 0x40000,
									x[3] % 65536,
									((x[0x4] % 262144)) * 0X2 + 0X1,
									x[5] % 0x400,
									x[6],
									x[7],
								});
							return nil, e, x;
						end;
					end;
				else
					if R > 98675e-1 then
						if R == 0X353F then
							x = {};
							return 65928, e, x;
						end;
					else
						if R == 0X17d8 then
							e = (((((p * 2654435761) % 4294967296 + D * 40503) + P * 0x61) + z)) % 4294967296;
							return 13631, e, x;
						end;
					end;
				end;
			end;
			local U = 6104;
			while U do
				U, R, e = t(U, R, e);
			end;
			if r then
				return x(r, 1, r.n);
			end;
		end;
		local function n(D, P)
			local z;
			local R;
			local e;
			local r = I.unpack or vj;
			local function x(...)
				return { n = u("#", ...), ... };
			end;
			local function p(z, R, r)
				if 566845e-1 > z then
					if z > 0X27e1 then
						if z < 33574 then
							if z == 14768 then
								R = D[0x3b6429];
								return 0X15F53, R, r;
							end;
						else
							if z == 0xcc9C then
								P[0x1] = P[1] + #D[0XD7b2fd];
								return 91398, R, r;
							end;
						end;
					else
						if z == 5650 then
							r = D[9653459];
							return 0XEE3D, R, r;
						end;
					end;
				else
					if z > 75464 then
						if z > 906685e-1 then
							if z == 91398 then
								P[0X2] = P[2] + R[1];
								return 0x1612, R, r;
							end;
						else
							if z == 89939 then
								if not R then
									e = x();
									return nil, R, r;
								end;
								return 52380, R, r;
							end;
						end;
					else
						if z == 60989 then
							if r then
								for D = 1, #r, 1 do
									n(r[D], P);
								end;
							end;
							return nil, R, r;
						end;
					end;
				end;
			end;
			local l = 0x39b0;
			while l do
				l, z, R = p(l, z, R);
			end;
			if e then
				return r(e, 1, e.n);
			end;
		end;
		local function o(D, e, r)
			local p;
			local A;
			local U;
			local n, d, f, b, g, K;
			local a, s, E, k, c;
			local S;
			local B;
			local y, v;
			local V, C;
			local F;
			local i;
			local j = I.unpack or vj;
			local function DD(...)
				return { n = u("#", ...), ... };
			end;
			local function DP(p, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j)
				if p < 549825e-1 then
					if p < 282005e-1 then
						if p < 157385e-1 then
							if p > 6731 then
								if p == 0x2163 then
									U = D[0XD7b2FD];
									return 82859, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
								end;
							else
								if p == 0X1333 then
									if not A then
										i = DD(e);
										return nil, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
									end;
									return 8547, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
								end;
							end;
						else
							if p > 241865e-1 then
								if p == 25443 then
									for D = 0X1, 4, 1 do
										F[D] = {};
										v[l[D]] = F[D];
									end;
									return 74212, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
								end;
							else
								if p == 22930 then
									D[14136061] = v;
									return 0xC022, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
								end;
							end;
						end;
					else
						if p < 435055e-1 then
							if p < 343915e-1 then
								if p == 0X78Ee then
									if j then
										for D = 1, #j, 0x1 do
											e = o(j[D], e + 0x1, r);
										end;
									end;
									return 86057, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
								end;
							else
								if p == 37825 then
									j = D[0X934cd3];
									return 0x78eE, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
								end;
							end;
						else
							if p > 50019 then
								if p > 51599 then
									if p == 0xcC7a then
										v, V = {}, 0x1;
										return 0X12fd9, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
									end;
								else
									if p == 50852 then
										A = D[3892265];
										return 0x1333, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
									end;
								end;
							else
								if p == 49186 then
									D[0x3b6429] = nil;
									return 37825, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
								end;
							end;
						end;
					end;
				else
					if p < 787625e-1 then
						if p < 726485e-1 then
							if p > 64352 then
								if p == 71085 then
									d, f, b, g, K, a = A[0x3], A[0X4], A[5], A[6], A[7], A[0x8];
									return 0X1377C, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
								end;
							else
								if p == 0xe113 then
									B = ((r[0x6] + e * 7919)) % 0X100000000;
									return 95071, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
								end;
							end;
						else
							if 759985e-1 > p then
								if p == 0x121E4 then
									for D = 1, n, 0X1 do
										local e, r = {}, 0;
										for p = 1, #a, 0x1 do
											local l = a[p];
											local t, A = 0, 0x1;
											for e = 0x1, l[3], 0x1 do
												r = r + 1;
												local p, n = 0X18, 0x4;
												if e == l[3] then
													p, n = l[4], l[5];
												end;
												local o = 0X2 ^ p;
												local d = 0;
												for D = 1, n, 0x1 do
													d = d * 64 + x[W[R[z(P(-9043), 0x438478482cc)]](U, V)];
													V = V + 1;
												end;
												local f = ((((B * s + y * E) + D * k) + r * S)) % 4294967296;
												local b = f % 0x4000000;
												local g = ((b * b)) % 4294967296;
												B = (((g + y) + D)) % 4294967296;
												y = (((f + B) + r)) % 0x100000000;
												t = t + ((((d - ((B * c + y)) % o)) % o)) * A;
												A = A * 16777216;
											end;
											for D = l[0x1], l[0x2], 0x1 do
												local P = d[D];
												local z = t % P;
												t = ((t - z)) / P;
												e[D] = z;
											end;
										end;
										local p = K[D];
										if p then
											C[D] = -(((p * 65 + e[1]) + 1));
										else
											C[D] = e[1] + 1;
										end;
										local l, t = e[2], e[0X3];
										for P = 0X1, l, 1 do
											local z = e[0X3 + P];
											if t % 0X2 == 0x1 then
												F[P][D] = g[(z - b[P]) + 0x1];
											else
												F[P][D] = z + f[P];
											end;
											t = ((t - t % 0x2)) / 0X2;
										end;
									end;
									return 0X5992, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
								end;
							else
								if p == 77785 then
									C, F = {}, {};
									return 0X17582, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
								end;
							end;
						end;
					else
						if 84458 > p then
							if p < 812995e-1 then
								if p == 0x1377C then
									s, E, k, c, S = r[1], r[2], r[3], r[0x4], r[0x5];
									return 0Xe113, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
								end;
							else
								if p == 0X143Ab then
									n = A[1];
									return 0x115ad, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
								end;
							end;
						else
							if p < 90564 then
								if p == 86057 then
									i = DD(e);
									return nil, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
								end;
							else
								if p < 953445e-1 then
									if p == 95071 then
										y = ((r[7] + e * 0x19919)) % 0X100000000;
										return 52346, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
									end;
								else
									if p == 0x17582 then
										v[t] = C;
										return 25443, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, j;
									end;
								end;
							end;
						end;
					end;
				end;
			end;
			local Dw = 0Xc6a4;
			while Dw do
				Dw, p, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F = DP(Dw, p, A, U, n, d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F);
			end;
			if i then
				return j(i, 1, i.n);
			end;
		end;
		local function d(D, P, z)
			local R;
			local e;
			local r;
			local x;
			local p = I.unpack or vj;
			local function l(...)
				return { n = u("#", ...), ... };
			end;
			local function t(R, e, r, p)
				if R < 330935e-1 then
					if R > 124455e-1 then
						if 176695e-1 > R then
							if R == 15089 then
								p = { 0, 0 };
								return 20250, e, r, p;
							end;
						else
							if R == 0x4f1a then
								n(r[0x1], p);
								return 95509, e, r, p;
							end;
						end;
					else
						if R > 61105e-1 then
							if R == 9802 then
								r = e[z];
								return 0x3aF1, e, r, p;
							end;
						else
							if R == 0x973 then
								x = l(r);
								return nil, e, r, p;
							end;
						end;
					end;
				else
					if R < 894605e-1 then
						if 646745e-1 > R then
							if R == 45937 then
								for D = 0x1, P, 0x1 do
									e[D] = {};
								end;
								return 0x145d4, e, r, p;
							end;
						else
							if R == 83412 then
								for P = 0X1, #D, 0x1 do
									local z = D[P];
									for D = 0X1, #z, 0x1 do
										local P = z[D];
										local R = P[0X3];
										if P[4] then
											R = e[R];
										end;
										e[P[0X1]][P[0x2]] = R;
									end;
									D[P] = nil;
								end;
								return 0x264a, e, r, p;
							end;
						end;
					else
						if 96154 > R then
							if R == 95509 then
								o(r[1], 1, U(p[1], p[0x2], r[0X2]));
								return 2419, e, r, p;
							end;
						else
							if R == 0X17A1f then
								e = {};
								return 0XB371, e, r, p;
							end;
						end;
					end;
				end;
			end;
			local A = 0x17A1F;
			while A do
				A, R, e, r = t(A, R, e, r);
			end;
			if x then
				return p(x, 1, x.n);
			end;
		end;
		local f = 1;
		while true do
			if f <= 0X6 then
				if f <= 3 then
					if f <= 0X1 then
						if f == 1 then
							D = {
									"k9Mu5MVP9",
									"kI.<*4@9+",
									"_X6imlv62vM==",
									"kP^?-Z55X",
									"_8i3xrDvy1M==",
									"_gbtpQdH=",
									"k8dE9-Em",
									"_",
									"k[3jm#K:L&DH[PXir5$",
									"k&t]\'o9d;8*ELML3,\\WhPpKqJ?fr/YMVKl*]7^q_IcSYVF9GD\\Dfhq[&40V1^Au,Y/=^7`M\\L?*S#]<q/",
									"kMs=N_k*`jR1[,8",
									"kIn9j,Wr)",
									"_fdH=",
									"_h5gQr6==",
									"_5e==",
									"_+z2cEy10BHA=",
									"_jCSS3+cgOiNgqDT45GTcS5O5a1VaqbM=",
									"kdAm+Hgn",
									"_fe==",
									"_3cLYE6rp",
									"kR/fil?p",
									"kR97R",
									"_OB==",
									"_he==",
									"_tM==",
									"_iWEavBblRyy6",
									"_CFcLAe==",
									"kff\'`?[9RD",
									"_fwDwiqjq96==",
									"_woEw5DUF5Q3xpr9sXjRWIRN3YLwgH4fUonKkWoVbPD5hq6U5cCsi/6uFyBh=",
									"k[qb&",
									"_9mXD",
									"_K6==",
									"kh-O_hlj6]H*Z4",
									"_t6v0CB==",
									"_ne==",
									"kOhe6DDY0",
									"k2As@njcT",
									"k0V85",
									"k\'\"\'MOc8mUd;$ID;W&93&i6",
									"_sYc/Qb8qx6==",
									"_+nNix9JegnEBkALHKG0xHe==",
									"_OzFEsOvssGvycXW+Zje6R7SG5e==",
									"k_QZ&8@R;?/D3q\\>=3^U9da=%+bi.E!IP>Z1&B[iRg;[BoQ\"]hF<H96=k+[=+",
									"kr,;K]VbNB",
									"kr48fV>cA`l\\%BN1:BS,C-*Z,;iZC[DAP\\KdakRSq\\om?Rg\\mKH/dY",
									"_b0Y1RJfaxpz=",
									"k=J;Im&]sbp>hbZRHIsC\\b$*=f5cbJEhudiNun`A4AiL\"7[iNDKaH;uS/e\"P7a.AKhk1^hE%(9=`r^Tal\'Ke)JVPLVY#Km3",
									"_b1qN9M==",
									"_hIf1X9/laWBsppQb2F3jILorBb5klhGw/RAZMye=",
									"_XX0MJF1L",
									"k1s&VY",
									"k0+d74Z4D",
									"_UFuCf3+=",
									"kc7",
									"k+0A4cZ_NfIRa\")GA;?5,\',IgYip*MAT-@",
									"_GLpQ61X2AgFT3AnD",
									"kgak_4",
									"_vB==",
									"khmAcn$:",
									"_BB3YWl3KMg+VGqW44iTxPPJCGKKluWHC5qfLuMzEyTbdxidjfQ+TE5ZLW8GzGmSo/UI=",
									"kM.",
									"ksC0o",
									"k\"i",
									"_VDnt",
									"k4-MZ#p3",
									"_ER7MnXbr5M==",
									"kOa",
									"_okZmsRVQVNH9ce==",
									"k_X9A35b<`(=ueK%Tf[9hQs%EgbX/Y>!ps7IfP^hG",
									"_Ee==",
									"k:.:R8&lE",
									"_GuogmSSFizNIC0bTbnGWCcjTdN7BJ4IQEm6FtCv8EkvWOmMULffhQUz=",
									"k%_7IHaln:H",
									"kC9akN",
									"k1+fl-1nB",
									"_YNaNdjR82ne=",
									"_Z9Ro",
									"_1Yi727LzbPV+9xuo4D6aFPuoyM==",
									"_MgO9nIoG",
									"kdf",
									"_fcxQCdvl+WjKT9p2cFrUArTGcTlNbJfl1UB=",
									"_zB6SDyQvvlH2oTj8qtASvxBghVOT",
									"klAo?I;m",
									"k,bj3:Bh*",
									"_UA4i0jH=",
									"_Z3hv20puBZVYv6jFMH2l7HBQtG8l/J1tqx1YVmBvdgE7CVp4Tr/EqitX8SnkcAd2eyWOZ8NNXZV96U4kMlFVnhD3ZuqFWBvU7fXGwWN3Ofg2gZGodslk1C8MlUd98H+aw9VTXL+/xxXA4xIM0zMkNCKJrbUsqDfDd7egOELCCe1h7b9hPAbjgV1RuMEFpj7FWJeGu2kURaACizJqaA+euESdp2IbdH8aym+R6SdJP9xo6m8+GC4R2vse0H1DW+OBRo2WjdUpUDURqjKRQgmEUaP9q6w9+LEuoEYSMeZWgzLGgm3+uVzzmhuhv3eBoCPMfA8TY/3oJxbbNbYEDtZDqijjks+cobF6HpjkNqp0oXPYOzUKibCsTrTke7Y5zleq34buwmep9B00NPm6tZUPWiSOSawW4FxdxzwPjMiQ/l6hJn8vA6JWZuHoedjybGvA54HrmchSZqvGKrbh4K4Mc0LvRV7eqeOgjT+CaNmqpBH+GeXPA3jru8mpH60g9JvSTdRHHQI5nWvknEh4DaVbMC3EuKqpvSK5yN2/q9qo4j0UF/kmnXZlf28mHSlsczVX1u9SEjMg4r2yWLZ3yyFyaXQdgAEqe0TPFaZqHmOFlTshC4bIn/CU1c25lxMTiPkydHLNEjv191EPLJsHgVjddR6MtfKYKaNNaDHELeNy0URECxdPyiwxeVboxrAMuE7Xwo29YyIR+tRMVJDlt3G6CNU+1GvYCGL1t0ptdWEZ0/GyBQV0FcfatgFCxHjsJuRHC8vxzbEfP3rJLl9BhrjQD16S5+TdNbWe3bVEwA0i2KKILc1ZI2p86g+dM8+/6i6AYHaIV/39RD5W9rKg2yXRGpsXw0PADBI2nj7xmmftyxF9HX6wpZVV/f5J/Hvl4qY2rLWCCS76SwSK6+UCrmc9d/IezFVbHmbxQc7Sf6HlxLupeOvlR5/7W2f9mojPemINFBYYFult8JdiclEO4NDVSTSMPkotAgztGzQWEiw94a2Nv2LpkKjq3rtmq6==",
									"kL$\'V[",
									"kQqMO4VA;Qci;rYUn>",
									"_fBpL+UH=",
									"_HMfncQDW",
									"k1?\"X",
									"kr7LR\"A)",
									"_z0p8BM==",
									"k,%\\KSTY",
									"_C6dU2GSK4/A37mrPHtV2IHqlpz42YSZ440D3n6wm",
									"kl\"0!-",
									"_DF3w4nH=",
									"k1;_eJ",
									"_XLWcfirhjRw0",
									"ku$HD?i)",
									"kM$97_",
									"_yfLVUqsADBDsQ9IprVFJZc0TOSP03OWpdYuETrMEXkv5vi7WVY+um0MKKql082Iobrb7",
								};
							f = 0X2;
						end;
					else
						if f <= 0X2 then
							if f == 2 then
								for P, z in J({ { 0x1, 0X67 }, { 0X1, 57 }, { 58, 103 } }) do
									while z[0x1] < z[2] do
										D[z[1]], D[z[2]], z[0X1], z[0X2] = D[z[0x2]], D[z[0X1]], z[1] + 0X1, z[0x2] - 1;
									end;
								end;
								f = 0X3;
							end;
						else
							if f == 0x3 then
								do
									local P = I.concat;
									local z = W.sub;
									local R = W.len;
									local e = D;
									local r = {
											["-"] = 0X4f,
											D = 0x3B,
											Z = 4,
											["?"] = 14,
											P = 2,
											["5"] = 58,
											["\\"] = 13,
											["2"] = 46,
											["!"] = 67,
											K = 61,
											h = 0X1D,
											l = 0x15,
											["4"] = 0X2c,
											["="] = 40,
											n = 0x1b,
											N = 56,
											["$"] = 73,
											["("] = 0X11,
											["@"] = 70,
											c = 0x23,
											["\""] = 0X13,
											B = 0X1A,
											["^"] = 0X10,
											s = 55,
											["&"] = 0x12,
											q = 3,
											["9"] = 64,
											["1"] = 31,
											H = 0,
											["["] = 53,
											A = 0x2a,
											[")"] = 8,
											O = 0x41,
											T = 0x4D,
											I = 0x26,
											["8"] = 51,
											Q = 20,
											k = 37,
											L = 0X24,
											["\'"] = 0X4c,
											W = 0x5,
											[";"] = 80,
											G = 32,
											b = 0X7,
											["%"] = 15,
											d = 0x29,
											g = 9,
											M = 0x1e,
											["6"] = 0X3f,
											[">"] = 0X36,
											[","] = 69,
											u = 52,
											f = 39,
											E = 62,
											o = 10,
											["<"] = 71,
											X = 0X16,
											["0"] = 0X42,
											["/"] = 28,
											r = 47,
											["7"] = 57,
											["3"] = 72,
											["]"] = 0x53,
											C = 0X44,
											Y = 0XB,
											["`"] = 33,
											m = 84,
											p = 0xc,
											["*"] = 34,
											J = 74,
											["#"] = 49,
											["."] = 45,
											t = 43,
											j = 0x18,
											e = 0x19,
											S = 0x52,
											[":"] = 0x17,
											V = 0X6,
											i = 0X4e,
											U = 50,
											R = 1,
											["+"] = 0x51,
											F = 75,
											a = 0x30,
											_ = 0x3C,
										};
									local x = ed;
									local p = W.char;
									local l = N.floor;
									local t = {
											q = 0x25,
											y = 42,
											R = 0Xc,
											W = 6,
											B = 48,
											["6"] = 0,
											F = 0X39,
											w = 14,
											o = 35,
											D = 39,
											["/"] = 41,
											f = 52,
											Q = 27,
											I = 0X38,
											b = 38,
											Y = 0X35,
											M = 0X20,
											S = 62,
											i = 0X3,
											h = 28,
											E = 0X3B,
											H = 8,
											["4"] = 54,
											l = 26,
											["2"] = 0X13,
											["1"] = 0x7,
											p = 0X2F,
											U = 9,
											v = 0X32,
											["8"] = 17,
											x = 30,
											d = 0x37,
											c = 61,
											u = 0X2,
											J = 44,
											["0"] = 1,
											C = 0X21,
											V = 31,
											P = 0x14,
											j = 0x4,
											t = 49,
											X = 0X33,
											s = 23,
											L = 11,
											n = 18,
											["7"] = 0xF,
											G = 10,
											z = 40,
											["3"] = 21,
											T = 0X24,
											O = 0Xd,
											["5"] = 0X5,
											["9"] = 0X1d,
											r = 34,
											g = 0x19,
											a = 22,
											K = 0x2D,
											e = 0x10,
											N = 46,
											["+"] = 0x18,
											k = 63,
											m = 58,
											Z = 43,
											A = 60,
										};
									local A = I.insert;
									for D = 1, #e, 0X1 do
										local U = e[D];
										if x(U) == "string" then
											local x = z(U, 1, 1);
											if x == "_" then
												U = z(U, 0X2);
												local r = R(U);
												local x = {};
												local n = 1;
												local o = 0;
												local d = 0;
												while n <= r do
													local D = z(U, n, n);
													local P = t[D];
													if P then
														o = o + P * (64 ^ ((3 - d)));
														d = d + 0X1;
														if d == 0x4 then
															d = 0;
															local D = l(o / 65536);
															local P = l((o % 65536) / 0X100);
															local z = o % 256;
															A(x, p(D, P, z));
															o = 0;
														end;
													elseif D == "=" then
														A(x, p(l(o / 0X10000)));
														if n >= r or z(U, n + 0x1, n + 0X1) ~= "=" then
															A(x, p(l((o % 65536) / 256)));
														end;
														break;
													end;
													n = n + 0x1;
												end;
												e[D] = P(x);
											elseif x == "k" then
												U = z(U, 0x2);
												local x = R(U);
												local t = {};
												local n = 0x1;
												while n <= x do
													local D = (x - n) + 0X1;
													local P = D >= 0X5 and 5 or D;
													local R = 0;
													local e = P > 1;
													for D = 0, 4, 0X1 do
														local x;
														if D < P then
															local P = z(U, n + D, n + D);
															x = r[P];
															if not x then
																e = false;
																break;
															end;
														else
															x = 84;
														end;
														R = R * 0x55 + x;
													end;
													if e then
														local D = l(R / 16777216) % 256;
														local z = l(R / 0X10000) % 0X100;
														local e = l(R / 256) % 256;
														local r = R % 256;
														if P == 0X5 then
															A(t, p(D, z, e, r));
														elseif P == 4 then
															A(t, p(D, z, e));
														elseif P == 0x3 then
															A(t, p(D, z));
														elseif P == 2 then
															A(t, p(D));
														end;
													end;
													n = n + P;
												end;
												e[D] = P(t);
											end;
										end;
									end;
								end;
								f = 0X4;
							end;
						end;
					end;
				else
					if f <= 4 then
						if f == 0x4 then
							do
								local D = N[P(-0X233E)];
								local e = W[P(-0x2348)];
								local r = 0;
								local x = O({}, { [P(-8987)] = function(D, z)
											local R;
											local e;
											local r = I.unpack or vj;
											local function x(...)
												return { n = u("#", ...), ... };
											end;
											local function p(R, r)
												if 0X77C2 > R then
													if R == 1269 then
														r = W[P(-9032)](z - 0X1);
														return 60047, r;
													end;
												else
													if 647455e-1 > R then
														if R == 60047 then
															D[z] = r;
															return 69444, r;
														end;
													else
														if R == 0X10f44 then
															e = x(r);
															return nil, r;
														end;
													end;
												end;
											end;
											local l = 1269;
											while l do
												l, R = p(l, R);
											end;
											if e then
												return r(e, 1, e.n);
											end;
										end });
								local p = 2;
								local l = {};
								local function t()
									local P;
									local z;
									local R;
									local e = I.unpack or vj;
									local function x(...)
										return { n = u("#", ...), ... };
									end;
									local function t(P, z, e)
										if P > 223105e-1 then
											if 391695e-1 > P then
												if P == 33736 then
													z = #l;
													return 10885, z, e;
												end;
											else
												if P > 52542 then
													if P == 0xec41 then
														l[z] = nil;
														return 0xAe3b, z, e;
													end;
												else
													if P == 0XAE3b then
														R = x(e);
														return nil, z, e;
													end;
												end;
											end;
										else
											if P < 78635e-1 then
												if P == 0X12Ea then
													if #l == 0 then
														r = ((r * 0Xd9 + 22699322507301)) % 0X200000000000;
														repeat
															p = (p * 71) % 0X101;
														until p ~= 0X1;
														local P = p % 32;
														local z = 13 - ((p - P)) / 32;
														local R = (D(r / 0X2 ^ z) % 0X100000000) / 2 ^ P;
														local e = D((R % 1) * 4294967296) + D(R);
														local x = e % 65536;
														local t = ((e - x)) / 0X10000;
														l = {
																x % 256,
																((x - x % 256)) / 256,
																t % 0x100,
																((t - t % 0x100)) / 256,
															};
													end;
													return 0X83C8, z, e;
												end;
											else
												if P == 0x2a85 then
													e = l[z];
													return 60481, z, e;
												end;
											end;
										end;
									end;
									local A = 4842;
									while A do
										A, P, z = t(A, P, z);
									end;
									if R then
										return e(R, 0x1, R.n);
									end;
								end;
								local A = {};
								R = O({}, { [P(-0X231B)] = A, [P(-0x2339)] = nil });
								function z(D, z)
									local R;
									local e;
									local U = I.unpack or vj;
									local function n(...)
										return { n = u("#", ...), ... };
									end;
									local function o(R, U)
										if 361905e-1 > R then
											if R == 33808 then
												U = A;
												return 0X96aD, U;
											end;
										else
											if R < 60399 then
												if R == 38573 then
													if (U[z]) then
														e = n(z);
														return nil, U;
													else
														l = {};
														local R = x;
														r = z % 0X200000000000;
														p = z % 255 + 0X2;
														local e = #D;
														local A = {};
														local n = 0X38;
														local o = W[P(-0X2377)];
														for P = 0X1, e, 0x1 do
															n = (((o(D, P) + t()) + n)) % 256;
															A[P] = R[n + 1];
														end;
														U[z] = I[P(-0x235F)](A);
													end;
													return 82225, U;
												end;
											else
												if R == 0x14131 then
													e = n(z);
													return nil, U;
												end;
											end;
										end;
									end;
									local d = 33808;
									while d do
										d, R = o(d, R);
									end;
									if e then
										return U(e, 1, e.n);
									end;
								end;
							end;
							f = 0x5;
						end;
					else
						if f <= 5 then
							if f == 0x5 then
								e = {
										R[z(P(-8990), 0X1F65F8Aa3325)],
										R[z(P(-9056), 14218419986045)],
										R[z(P(-0X2368), 7133147104641)],
										R[z(P(-0x235b), 0X1D324afD835E)],
										R[z(P(-0X2371), 0X1dEB2c03AddC)],
										R[z(P(-0x232a), 0X1a3398379d69)],
										R[z(P(-0X232b), 31754363081046)],
										R[z(P(-9046), 11675691161321)],
										R[z(P(-9009), 11329281474409)],
										R[z(P(-9050), 20382664065993)],
										R[z(P(-0x237A), 0X1D4550430A2e)],
										R[z(P(-9069), 0X17e198eEdd61)],
										R[z(P(-0x2372), 2976371836281)],
										R[z(P(-0x2336), 0X2F7aaE52943)],
										R[z(P(-9008), 4985187299805)],
										R[z(P(-9031), 0x1193aA6CDe6a)],
										R[z(P(-9020), 30095625547646)],
										R[z(P(-0x236b), 17751034463456)],
										R[z(P(-0x2367), 0x1cE57399A3F4)],
										R[z(P(-0x235d), 5453464151061)],
										R[z(P(-8997), 0x127b75EB50bB)],
										R[z(P(-0X235c), 0x1895Dd69B74c)],
										R[z(P(-9054), 25783683229502)],
										R[z(P(-0x2379), 0X8D1823daA8)],
										R[z(P(-0x2318), 23662533846740)],
										R[z(P(-9026), 0X349d849aF2d)],
										R[z(P(-0X2352), 0x1152e2cC69E5)],
										R[z(P(-0X2344), 0X1cF96312b4da)],
										R[z(P(-9013), 31218269674473)],
										R[z(P(-0x2337), 0X155418e4994)],
										R[z(P(-0x2319), 0x10976bBFB671)],
										R[z(P(-8988), 0x2d462150740)],
										R[z(P(-0x234d), 13050039627098)],
										R[z(P(-0X232f), 0xb9BE80C4C53)],
										R[z(P(-9019), 0xC25e635ad88)],
										R[z(P(-0X231A), 9048218177742)],
										R[z(P(-9078), 2850917743436)],
										R[z(P(-0x2320), 0X1C32C121cA93)],
										R[z(P(-9072), 15739485611049)],
										R[z(P(-9076), 0x901324B54C6)],
										R[z(P(-9011), 14018932888686)],
										R[z(P(-0X236A), 0x2e724F22e57)],
										R[z(P(-8994), 0xc2B599dC3C6)],
										R[z(P(-8991), 0x15d4a5E9179e)],
										R[z(P(-8995), 0XbA9668372b6)],
										R[z(P(-0X233F), 14777386709291)],
										R[z(P(-9000), 0X2DC5f270965)],
										R[z(P(-0x2366), 14837533153181)],
										R[z(P(-8993), 0Xa0D5126d563)],
										R[z(P(-0X2355), 16644655228091)],
										R[z(P(-0X2327), 0X165918161F8e)],
										R[z(P(-9025), 0x11EA6767c531)],
										R[z(P(-9010), 28993886974874)],
										R[z(P(-9080), 9585509705996)],
										R[z(P(-9077), 0x176843B4df27)],
										R[z(P(-0X2338), 0xD7b99B28acb)],
										R[z(P(-0x236E), 0x1Ea46733A21B)],
										R[z(P(-9060), 0x15f3712BB6e5)],
										R[z(P(-0X2316), 0X25CF700aAbf)],
										R[z(P(-9058), 27877033447261)],
										R[z(P(-0x2351), 0X38d6fc9452E)],
										R[z(P(-8983), 791128458711)],
										R[z(P(-9049), 31157435915477)],
										R[z(P(-0X2363), 20268436054439)],
										R[z(P(-0X2373), 0xFaD6478C5E5)],
										R[z(P(-9084), 27795243907362)],
										R[z(P(-9061), 30515678627006)],
										R[z(P(-9030), 2368730402712)],
									};
								f = 0X6;
							end;
						else
							if f == 6 then
								r = R[z(P(-9018), 13866342575015)];
								f = 7;
							end;
						end;
					end;
				end;
			else
				if f <= 9 then
					if f <= 0x7 then
						if f == 0x7 then
							x = {};
							f = 8;
						end;
					else
						if f <= 0X8 then
							if f == 0x8 then
								p = 0;
								f = 9;
							end;
						else
							if f == 9 then
								for D = 0X1, 0x40, 0x1 do
									local P = r:byte(D);
									x[P] = D - 0X1;
									p = p + P;
								end;
								f = 0Xa;
							end;
						end;
					end;
				else
					if f <= 10 then
						if f == 0XA then
							l = {
									0X72cC5c,
									8466996,
									3898373,
									0xA2D191,
								};
							f = 0xb;
						end;
					else
						if f <= 11 then
							if f == 0xb then
								t = 5252006;
								f = 12;
							end;
						else
							if f == 12 then
								return ((function(D, P, z, R, r, x, p, l, t, A, U, n, ...)
									local o;
									local d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, i, j, DD, DP, Dw, Dz, DW, Dq, DR, De, Dr, Dx, Dp, Dl, Dt, DA, DU, Dn, DN, Do, Dd, Df, DJ, Dh, DL, Db, Dg, DK, Da, DO, Du, DY, DG, DH, Dm, Ds, DE, Dk, Dc, DQ, DS, DM, DT, DB, Dy, Dv, DV, DC, DI, DZ, DF;
									local DX, Di;
									local Dj;
									local PD;
									local PP, Pw;
									local Pz, PW;
									local Pq, PR;
									local Pe;
									local Pr;
									local Px;
									local Pp;
									local Pl;
									local Pt;
									local PA;
									local PU;
									local Pn;
									local function PN(...)
										local D;
										local P = I.unpack or vj;
										local function z(...)
											return { n = u("#", ...), ... };
										end;
										local function R(P, ...)
											if P == 30941 then
												D = z({ [-6431509] = Pz(s, ...), ... });
												return nil, ...;
											end;
										end;
										local e = 30941;
										while e do
											e = R(e, ...);
										end;
										if D then
											return P(D, 1, D.n);
										end;
									end;
									local Po;
									local Pd;
									local Pf;
									local PJ;
									local Ph;
									local PL;
									local Pb;
									local Pg;
									local function PK(D)
										local function P(P)
											if P == 81595 then
												Pw(Dw .. Pr(D), 0);
												return nil;
											end;
										end;
										local z = 81595;
										while z do
											z = P(z);
										end;
									end;
									local function Pa()
										local D;
										local P;
										local z;
										local R = I.unpack or vj;
										local function e(...)
											return { n = u("#", ...), ... };
										end;
										local function r(D, P, R)
											if D > 41883 then
												if D > 44270.5 then
													if D < 71384.5 then
														if D == 46548 then
															if not R then
																R = { [c] = 0, [S] = 0 };
																Ph[P] = R;
															end;
															return 41993, P, R;
														end;
													else
														if D == 96221 then
															if not P then
																z = e(PJ);
																return nil, P, R;
															end;
															return 24699, P, R;
														end;
													end;
												else
													if D == 41993 then
														z = e(R);
														return nil, P, R;
													end;
												end;
											else
												if D > 33236 then
													if D == 41773 then
														P = Pt and Pt();
														return 96221, P, R;
													end;
												else
													if D == 24699 then
														R = Ph[P];
														return 46548, P, R;
													end;
												end;
											end;
										end;
										local x = 41773;
										while x do
											x, D, P = r(x, D, P);
										end;
										if z then
											return R(z, 1, z.n);
										end;
									end;
									local function PO(D, P)
										local z;
										local R;
										local e = I.unpack or vj;
										local function r(...)
											return { n = u("#", ...), ... };
										end;
										local function x(z, e)
											if z > 49766.5 then
												if z > 70146.5 then
													if z == 73854 then
														e = (D[c] - P) + 1;
														return 17731, e;
													end;
												else
													if z == 66439 then
														if P == 0 then
															R = r(nil);
															return nil, e;
														end;
														return 73854, e;
													end;
												end;
											else
												if z > 25412.5 then
													if z == 33094 then
														R = r(D[e]);
														return nil, e;
													end;
												else
													if z == 17731 then
														if e < 1 then
															R = r(nil);
															return nil, e;
														end;
														return 33094, e;
													end;
												end;
											end;
										end;
										local p = 66439;
										while p do
											p, z = x(p, z);
										end;
										if R then
											return e(R, 1, R.n);
										end;
									end;
									local function Pu(D, P)
										local z;
										local R;
										local e = I.unpack or vj;
										local function r(...)
											return { n = u("#", ...), ... };
										end;
										local function x(z, e)
											if z > 18574 then
												if 40488 > z then
													if z == 21476 then
														e = PO(D, P);
														return 59500, e;
													end;
												else
													if z == 59500 then
														if e then
															if not e[1] and (DX and e[2]) then
																e[1] = DX(e[2]);
															end;
															R = r(e[1]);
															return nil, e;
														end;
														return 15672, e;
													end;
												end;
											else
												if z < 15269.5 then
													if z == 14867 then
														if P == 0 then
															R = r(PL);
															return nil, e;
														end;
														return 21476, e;
													end;
												else
													if z == 15672 then
														if DX then
															R = r(DX(P + 1));
															return nil, e;
														end;
														return nil, e;
													end;
												end;
											end;
										end;
										local p = 14867;
										while p do
											p, z = x(p, z);
										end;
										if R then
											return e(R, 1, R.n);
										end;
									end;
									local function PY(D, P, ...)
										local z;
										local function R(R, e)
											local r;
											local x;
											local p = I.unpack or vj;
											local function l(...)
												return { n = u("#", ...), ... };
											end;
											local function t(r, p)
												if 31569.5 > r then
													if r == 5164 then
														p = P(R, e);
														return 57975, p;
													end;
												else
													if r > 69360 then
														if r == 80745 then
															x = l(p);
															return nil, p;
														end;
													else
														if r == 57975 then
															if #D ~= z then
																Pw(DW, 2);
															end;
															return 80745, p;
														end;
													end;
												end;
											end;
											local A = 5164;
											while A do
												A, r = t(A, r);
											end;
											if x then
												return p(x, 1, x.n);
											end;
										end;
										local e;
										local r = I.unpack or vj;
										local function x(...)
											return { n = u("#", ...), ... };
										end;
										local function p(r, ...)
											if r > 59858.5 then
												if 78193.5 > r then
													if r == 76162 then
														if P == nil then
															e = x(Px(D, ...));
															return nil, ...;
														end;
														return 80225, ...;
													end;
												else
													if r == 80225 then
														if ed(P) ~= Dz then
															e = x(Px(D, P, ...));
															return nil, ...;
														end;
														return 14115, ...;
													end;
												end;
											else
												if 28835 > r then
													if r == 14115 then
														z = #D;
														return 43555, ...;
													end;
												else
													if r == 43555 then
														e = x(Px(D, R, ...));
														return nil, ...;
													end;
												end;
											end;
										end;
										local l = 76162;
										while l do
											l = p(l, ...);
										end;
										if e then
											return r(e, 1, e.n);
										end;
									end;
									local function PG(D)
										local P;
										local z;
										local R;
										local e;
										local r;
										local x = I.unpack or vj;
										local function p(...)
											return { n = u("#", ...), ... };
										end;
										local function l(P, z, R, e, x)
											if 55980.5 > P then
												if P < 33253 then
													if 19364.5 > P then
														if P == 17348 then
															if x == 0 and (z[c] > 0 and R > z[c]) then
																r = p(Pw(Dq, 2));
																return nil, z, R, e, x;
															end;
															return 65726, z, R, e, x;
														end;
													else
														if P == 21381 then
															if ed(D) == Dz then
																if DX then
																	r = p(DX(D));
																	return nil, z, R, e, x;
																end;
																r = p(nil);
																return nil, z, R, e, x;
															end;
															return 75337, z, R, e, x;
														end;
													end;
												else
													if 46754.5 > P then
														if P == 45125 then
															x = e and e[5] or 0;
															return 17348, z, R, e, x;
														end;
													else
														if P == 48384 then
															r = p(Pu(z, R));
															return nil, z, R, e, x;
														end;
													end;
												end;
											else
												if 70531.5 > P then
													if P > 64651.5 then
														if P == 65726 then
															if x > 0 then
																if R <= x then
																	r = p(DX(R + 1));
																	return nil, z, R, e, x;
																end;
																local D = PO(z, R - x);
																if D then
																	if not D[1] and (DX and D[2]) then
																		D[1] = DX(D[2]);
																	end;
																	r = p(D[1]);
																	return nil, z, R, e, x;
																end;
																r = p(DX(R + 1));
																return nil, z, R, e, x;
															end;
															return 48384, z, R, e, x;
														end;
													else
														if P == 63577 then
															R = PP(D) or 1;
															return 78912, z, R, e, x;
														end;
													end;
												else
													if 77124.5 > P then
														if P == 75337 then
															z = Pa();
															return 63577, z, R, e, x;
														end;
													else
														if P == 78912 then
															e = PO(z, 1);
															return 45125, z, R, e, x;
														end;
													end;
												end;
											end;
										end;
										local t = 21381;
										while t do
											t, P, z, R, e = l(t, P, z, R, e);
										end;
										if r then
											return x(r, 1, r.n);
										end;
									end;
									local function PH(D, P)
										local z;
										local R;
										local e = I.unpack or vj;
										local function r(...)
											return { n = u("#", ...), ... };
										end;
										local function x(z, e)
											if 36068 > z then
												if z < 16384 then
													if z == 4921 then
														if Pd[D] then
															Pw(Dr, 2);
														end;
														return 36144, e;
													end;
												else
													if z < 31919.5 then
														if z == 27847 then
															R = r(D);
															return nil, e;
														end;
													else
														if z == 35992 then
															if ed(D) == DR then
																local z = PO(e, 1);
																local x = z and z[5] or 0;
																if x > 0 then
																	if D <= x then
																		R = r(Di(D + 1, P));
																		return nil, e;
																	end;
																	D = D - x;
																end;
																if D == 0 then
																	PL = P;
																	R = r();
																	return nil, e;
																end;
																local p = PO(e, D);
																if p then
																	p[1] = P;
																	if Di and p[2] then
																		Di(p[2], P);
																	end;
																	R = r(p[2]);
																	return nil, e;
																end;
																if Di then
																	R = r(Di(D + 1, P));
																	return nil, e;
																end;
																Pw(De, 2);
															end;
															return 4921, e;
														end;
													end;
												end;
											else
												if z > 47339.5 then
													if z > 67082.5 then
														if z == 75630 then
															e = Pa();
															return 35992, e;
														end;
													else
														if z == 58535 then
															for z = 1, e[c], 1 do
																if e[z][2] == D then
																	e[z][1] = P;
																end;
															end;
															return 27847, e;
														end;
													end;
												else
													if z == 36144 then
														if Di then
															Di(D, P);
														end;
														return 58535, e;
													end;
												end;
											end;
										end;
										local p = 75630;
										while p do
											p, z = x(p, z);
										end;
										if R then
											return e(R, 1, R.n);
										end;
									end;
									local function Pm(D, P)
										local z, R;
										local e;
										local r = I.unpack or vj;
										local function x(...)
											return { n = u("#", ...), ... };
										end;
										local function p(z, R, r)
											if z > 30679 then
												if z < 57716.5 then
													if z == 47880 then
														R, r = Pl(D, P);
														return 13478, R, r;
													end;
												else
													if z == 67553 then
														e = x(R, r);
														return nil, R, r;
													end;
												end;
											else
												if z == 13478 then
													if R and Di then
														Di(R, PL);
													end;
													return 67553, R, r;
												end;
											end;
										end;
										local l = 47880;
										while l do
											l, z, R = p(l, z, R);
										end;
										if e then
											return r(e, 1, e.n);
										end;
									end;
									local function Ps(D, P)
										local z;
										local R;
										local e;
										local r;
										local x;
										local p;
										local l = I.unpack or vj;
										local function t(...)
											return { n = u("#", ...), ... };
										end;
										local function A(z, R, e, r, x, l)
											if z < 35131 then
												if 21011 > z then
													if 19759.5 > z then
														if z == 19473 then
															if x == 0 then
																p = t(Pw(D, 0));
																return nil, R, e, r, x, l;
															end;
															return 35396, R, e, r, x, l;
														end;
													else
														if z == 20046 then
															l = PO(R, x);
															return 37782, R, e, r, x, l;
														end;
													end;
												else
													if 24948 > z then
														if z == 21976 then
															e = PO(R, 1);
															return 60061, R, e, r, x, l;
														end;
													else
														if z > 31393 then
															if z == 34866 then
																x = PP(P) or 1;
																return 19473, R, e, r, x, l;
															end;
														else
															if z == 27920 then
																if ed(D) ~= V then
																	p = t(Pw(D, P));
																	return nil, R, e, r, x, l;
																end;
																return 79808, R, e, r, x, l;
															end;
														end;
													end;
												end;
											else
												if 38376.5 > z then
													if 36589 > z then
														if z == 35396 then
															if r > 0 then
																p = t(Pw(D, x));
																return nil, R, e, r, x, l;
															end;
															return 20046, R, e, r, x, l;
														end;
													else
														if z == 37782 then
															if l then
																local P = l[4] or (l[3] and l[3][8732370]) or 0;
																p = t(Pw(((Pb or Dx)) .. (i .. (P .. (Dp .. D))), 0));
																return nil, R, e, r, x, l;
															end;
															return 38971, R, e, r, x, l;
														end;
													end;
												else
													if 49516 > z then
														if z == 38971 then
															p = t(Pw(D, x));
															return nil, R, e, r, x, l;
														end;
													else
														if z > 69934.5 then
															if z == 79808 then
																R = Pa();
																return 21976, R, e, r, x, l;
															end;
														else
															if z == 60061 then
																r = e and e[5] or 0;
																return 34866, R, e, r, x, l;
															end;
														end;
													end;
												end;
											end;
										end;
										local U = 27920;
										while U do
											U, z, R, e, r, x = A(U, z, R, e, r, x);
										end;
										if p then
											return l(p, 1, p.n);
										end;
									end;
									local function PE(...)
										local D;
										local P;
										local z;
										local R;
										local e;
										local r;
										local x;
										local p = I.unpack or vj;
										local function l(...)
											return { n = u("#", ...), ... };
										end;
										local function t(D, P, z, R, e, r, p, ...)
											if D < 33053 then
												if D > 14392.5 then
													if D < 24140 then
														if D == 21789 then
															e = PO(R, 1);
															return 63288, P, z, R, e, r, p, ...;
														end;
													else
														if 27679.5 > D then
															if D == 26491 then
																x = l(Pw(p, 0));
																return nil, P, z, R, e, r, p, ...;
															end;
														else
															if D == 28868 then
																if ed(p) == V then
																	x = l(Pw(((Pb or Dx)) .. (i .. (r .. (Dp .. p))), 0));
																	return nil, P, z, R, e, r, p, ...;
																end;
																return 26491, P, z, R, e, r, p, ...;
															end;
														end;
													end;
												else
													if 4481.5 > D then
														if D == 1967 then
															if P == 0 then
																x = l(Pw(Dl, 2));
																return nil, P, z, R, e, r, p, ...;
															end;
															return 95154, P, z, R, e, r, p, ...;
														end;
													else
														if D == 6996 then
															p = P > 1 and Pz(2, ...) or Dt;
															return 28868, P, z, R, e, r, p, ...;
														end;
													end;
												end;
											else
												if 50777 > D then
													if D > 37752 then
														if D == 38266 then
															if z then
																x = l(...);
																return nil, P, z, R, e, r, p, ...;
															end;
															return 37238, P, z, R, e, r, p, ...;
														end;
													else
														if D == 37238 then
															R = Pa();
															return 21789, P, z, R, e, r, p, ...;
														end;
													end;
												else
													if D > 70517.5 then
														if 86450.5 > D then
															if D == 77747 then
																P = Pz(s, ...);
																return 1967, P, z, R, e, r, p, ...;
															end;
														else
															if D == 95154 then
																z = ...;
																return 38266, P, z, R, e, r, p, ...;
															end;
														end;
													else
														if D == 63288 then
															r = e and e[4] or 0;
															return 6996, P, z, R, e, r, p, ...;
														end;
													end;
												end;
											end;
										end;
										local A = 77747;
										while A do
											A, D, P, z, R, e, r = t(A, D, P, z, R, e, r, ...);
										end;
										if x then
											return p(x, 1, x.n);
										end;
									end;
									local function Pk(D, ...)
										local P;
										local z;
										local R;
										local e;
										local r;
										local x = I.unpack or vj;
										local function p(...)
											return { n = u("#", ...), ... };
										end;
										local function l(P, z, R, e, x, ...)
											if 49646.5 > P then
												if P > 19296.5 then
													if P < 37807 then
														if P == 30603 then
															e = z[S];
															return 54282, z, R, e, x, ...;
														end;
													else
														if P == 45011 then
															if not x[1] then
																for D = R + 1, z[c], 1 do
																	z[D] = nil;
																end;
																z[c] = R;
																z[S] = e;
															end;
															return 75990, z, R, e, x, ...;
														end;
													end;
												else
													if P == 7990 then
														R = z[c];
														return 30603, z, R, e, x, ...;
													end;
												end;
											else
												if P < 64219.5 then
													if P == 54282 then
														x = PN(Pq(D, ...));
														return 45011, z, R, e, x, ...;
													end;
												else
													if 75073.5 > P then
														if P == 74157 then
															z = Pa();
															return 7990, z, R, e, x, ...;
														end;
													else
														if P == 75990 then
															r = p(Dj(x, 1, x[-6431509]));
															return nil, z, R, e, x, ...;
														end;
													end;
												end;
											end;
										end;
										local t = 74157;
										while t do
											t, P, z, R, e = l(t, P, z, R, e, ...);
										end;
										if r then
											return x(r, 1, r.n);
										end;
									end;
									local function Pc(D, P, ...)
										local z;
										local R;
										local e;
										local r;
										local x;
										local p = I.unpack or vj;
										local function l(...)
											return { n = u("#", ...), ... };
										end;
										local function t(z, R, e, r, p, ...)
											if 59532 > z then
												if z > 37678.5 then
													if z > 53912.5 then
														if z == 57957 then
															if not p[1] then
																for D = e + 1, R[c], 1 do
																	R[D] = nil;
																end;
																R[c] = e;
																R[S] = r;
															end;
															return 61107, R, e, r, p, ...;
														end;
													else
														if z == 49868 then
															r = R[S];
															return 74962, R, e, r, p, ...;
														end;
													end;
												else
													if z == 25489 then
														e = R[c];
														return 49868, R, e, r, p, ...;
													end;
												end;
											else
												if 65805 > z then
													if z == 61107 then
														x = l(Dj(p, 1, p[-6431509]));
														return nil, R, e, r, p, ...;
													end;
												else
													if 72732.5 > z then
														if z == 70503 then
															R = Pa();
															return 25489, R, e, r, p, ...;
														end;
													else
														if z == 74962 then
															p = PN(PR(D, P, ...));
															return 57957, R, e, r, p, ...;
														end;
													end;
												end;
											end;
										end;
										local A = 70503;
										while A do
											A, z, R, e, r = t(A, z, R, e, r, ...);
										end;
										if x then
											return p(x, 1, x.n);
										end;
									end;
									local function PQ(D)
										local P;
										local z;
										local R = I.unpack or vj;
										local function e(...)
											return { n = u("#", ...), ... };
										end;
										local function r(P, R)
											if P > 49844 then
												if P > 88573 then
													if P == 95870 then
														if ed(D) ~= V then
															z = e();
															return nil, R;
														end;
														return 81276, R;
													end;
												else
													if P == 81276 then
														R = {};
														return 18412, R;
													end;
												end;
											else
												if P == 18412 then
													for P = 1, #D, 1 do
														local z = D:sub(P, P);
														if not W[DA](DU, z, 1, true) then
															Pw(Dn, 2);
														end;
														if R[z] then
															Pw(DN, 2);
														end;
														R[z] = true;
													end;
													return nil, R;
												end;
											end;
										end;
										local x = 95870;
										while x do
											x, P = r(x, P);
										end;
										if z then
											return R(z, 1, z.n);
										end;
									end;
									local function PS(D, P, z)
										local R;
										local e;
										local r;
										local x;
										local p;
										local l;
										local t;
										local A;
										local U = I.unpack or vj;
										local function n(...)
											return { n = u("#", ...), ... };
										end;
										local function o(R, e, r, x, p, l, t, U)
											if 32283.5 > R then
												if R > 8348 then
													if 24792 > R then
														if R < 15044.5 then
															if R == 9325 then
																if ed(D) == DR then
																	local P = PO(r, 1);
																	local z = P and P[5] or 0;
																	if z > 0 then
																		if D <= z then
																			A = n(PU(D + 1, e));
																			return nil, e, r, x, p, l, t, U;
																		end;
																		D = D - z;
																	end;
																end;
																return 32403, e, r, x, p, l, t, U;
															end;
														else
															if R == 20764 then
																e = P;
																return 28820, e, r, x, p, l, t, U;
															end;
														end;
													else
														if 30492 > R then
															if R == 28820 then
																if ed(D) == DR and D < 0 then
																	Pw(Dh, 2);
																end;
																return 78559, e, r, x, p, l, t, U;
															end;
														else
															if R == 32164 then
																l = x and x[3];
																return 95538, e, r, x, p, l, t, U;
															end;
														end;
													end;
												else
													if R < 2467 then
														if R == 1299 then
															U = #e;
															return 32534, e, r, x, p, l, t, U;
														end;
													else
														if R < 5503 then
															if R == 3635 then
																if ed(D) == Do then
																	local R = Ph[D];
																	if not R or R[c] == 0 then
																		A = n(PU(D, P, z));
																		return nil, e, r, x, p, l, t, U;
																	end;
																	local o = PP(P) or 0;
																	local d;
																	if o == 0 then
																		d = R[R[c]];
																	else
																		d = R[(R[c] - o) + 1];
																	end;
																	local f = z;
																	if ed(f) ~= V then
																		A = n(PU(D, P, z));
																		return nil, e, r, x, p, l, t, U;
																	end;
																	PQ(f);
																	if not d then
																		if ed(f) ~= V then
																			A = n(nil);
																			return nil, e, r, x, p, l, t, U;
																		end;
																		local D = {};
																		A = n(Dj(D, 1, #f));
																		return nil, e, r, x, p, l, t, U;
																	end;
																	local b = d[3];
																	local g = {};
																	for D = 1, #f, 1 do
																		local P = f:sub(D, D);
																		if P == c then
																			g[D] = b and b[4875535] or F;
																		elseif P == B then
																			g[D] = Pb;
																		elseif P == Dd then
																			g[D] = d[4] or (b and b[8732370]) or -1;
																		elseif P == Df then
																			g[D] = d[2];
																		elseif P == DJ then
																			g[D] = b and #((b[14437437] or {})) or 0;
																			g[D + 1] = b and b[14504425] or false;
																		else
																			g[D] = nil;
																		end;
																	end;
																	local K = #f;
																	if f:find(DJ) then
																		K = K + 1;
																	end;
																	A = n(Dj(g, 1, K));
																	return nil, e, r, x, p, l, t, U;
																end;
																return 20764, e, r, x, p, l, t, U;
															end;
														else
															if R == 7371 then
																r = Pa();
																return 9325, e, r, x, p, l, t, U;
															end;
														end;
													end;
												end;
											else
												if 59198.5 > R then
													if R > 32468.5 then
														if R > 36405 then
															if R == 40276 then
																for D = 1, #e, 1 do
																	local P = e:sub(D, D);
																	if P == c then
																		t[D] = l and l[4875535] or F;
																	elseif P == B then
																		t[D] = Pb;
																	elseif P == Dd then
																		t[D] = (x and x[4]) or (l and l[8732370]) or -1;
																	elseif P == Df then
																		t[D] = p;
																	elseif P == DJ then
																		t[D] = l and #((l[14437437] or {})) or 0;
																		t[D + 1] = l and l[14504425] or false;
																	else
																		t[D] = nil;
																	end;
																end;
																return 1299, e, r, x, p, l, t, U;
															end;
														else
															if R == 32534 then
																if e:find(DJ) then
																	U = U + 1;
																end;
																return 91149, e, r, x, p, l, t, U;
															end;
														end;
													else
														if R == 32403 then
															if ed(D) == DR then
																if D == 0 then
																	if ed(e) ~= V then
																		A = n(PU(D, e));
																		return nil, e, r, x, p, l, t, U;
																	end;
																	local P = {};
																	for D = 1, #e, 1 do
																		local z = e:sub(D, D);
																		if z == c then
																			P[D] = K;
																		elseif z == B then
																			P[D] = DL;
																		elseif z == Dd then
																			P[D] = -1;
																		elseif z == Df then
																			P[D] = PS;
																		elseif z == DJ then
																			P[D] = 0;
																		else
																			P[D] = nil;
																		end;
																	end;
																	A = n(Dj(P, 1, #e));
																	return nil, e, r, x, p, l, t, U;
																end;
																x = PO(r, D);
																if not x then
																	if r[c] > 0 and ed(e) == V then
																		local D = {};
																		local P = #e;
																		if e:find(DJ) then
																			P = P + 1;
																		end;
																		A = n(Dj(D, 1, P));
																		return nil, e, r, x, p, l, t, U;
																	end;
																	A = n(PU(D + 1, e));
																	return nil, e, r, x, p, l, t, U;
																end;
																p = x[2];
															else
																if not Po[D] then
																	A = n(PU(D, e));
																	return nil, e, r, x, p, l, t, U;
																end;
																p = D;
																x = { [2] = D, [3] = Po[D] };
															end;
															return 78121, e, r, x, p, l, t, U;
														end;
													end;
												else
													if R > 84854 then
														if R > 93343.5 then
															if R == 95538 then
																t = {};
																return 40276, e, r, x, p, l, t, U;
															end;
														else
															if R == 91149 then
																A = n(Dj(t, 1, U));
																return nil, e, r, x, p, l, t, U;
															end;
														end;
													else
														if 78340 > R then
															if R == 78121 then
																if ed(e) ~= V then
																	A = n(PU(D, e));
																	return nil, e, r, x, p, l, t, U;
																end;
																return 32164, e, r, x, p, l, t, U;
															end;
														else
															if R == 78559 then
																PQ(e);
																return 7371, e, r, x, p, l, t, U;
															end;
														end;
													end;
												end;
											end;
										end;
										local d = 3635;
										while d do
											d, R, e, r, x, p, l, t = o(d, R, e, r, x, p, l, t);
										end;
										if A then
											return U(A, 1, A.n);
										end;
									end;
									local function PM(...)
										local D;
										local P;
										local z, R, e;
										local r;
										local x;
										local p;
										local l = I.unpack or vj;
										local function t(...)
											return { n = u("#", ...), ... };
										end;
										local function A(D, P, z, R, e, r, x, l, ...)
											if 47964 > D then
												if 26524.5 > D then
													if 15908.5 > D then
														if D == 9881 then
															if r ~= nil then
																x[#x + 1] = Pr(r);
															end;
															return 58956, P, z, R, e, r, x, l, ...;
														end;
													else
														if D == 21936 then
															for D = l, 1, -1 do
																local P = R[D];
																if P then
																	local D = P[3];
																	local z = D and D[4875535] or F;
																	local R = P[4] or (D and D[8732370]) or 0;
																	local e = ((Pb or Dx)) .. (i .. R);
																	if z ~= F then
																		e = e .. (Db .. z);
																	end;
																	x[#x + 1] = e;
																end;
															end;
															return 64952, P, z, R, e, r, x, l, ...;
														end;
													end;
												else
													if D < 34308.5 then
														if D == 31113 then
															P = PN(...);
															return 37504, P, z, R, e, r, x, l, ...;
														end;
													else
														if D == 37504 then
															z = P[1];
															return 92620, P, z, R, e, r, x, l, ...;
														end;
													end;
												end;
											else
												if 61954 > D then
													if D > 58690 then
														if D == 58956 then
															l = R[c] - e;
															return 67337, P, z, R, e, r, x, l, ...;
														end;
													else
														if D == 58424 then
															x = {};
															return 9881, P, z, R, e, r, x, l, ...;
														end;
													end;
												else
													if D > 66144.5 then
														if D > 79978.5 then
															if D == 92620 then
																if ed(z) == Do then
																	R = Ph[z] or { [c] = 0 };
																	r = P[2];
																	e = PP(P[3]) or 0;
																else
																	R = Pa();
																	r = z;
																	e = PP(P[2]) or 1;
																end;
																return 58424, P, z, R, e, r, x, l, ...;
															end;
														else
															if D == 67337 then
																if r ~= nil or ed(P[1]) ~= Do then
																	l = l + 1;
																end;
																return 21936, P, z, R, e, r, x, l, ...;
															end;
														end;
													else
														if D == 64952 then
															p = t(I[Dg](x, DK) .. DK);
															return nil, P, z, R, e, r, x, l, ...;
														end;
													end;
												end;
											end;
										end;
										local U = 31113;
										while U do
											U, D, P, z, R, e, r, x = A(U, D, P, z, R, e, r, x, ...);
										end;
										if p then
											return l(p, 1, p.n);
										end;
									end;
									local PT;
									local PB;
									local function Py(D, P, z, R, e, r, x)
										local p, l;
										local t;
										local A, U, n, o;
										local d;
										local b, g, K, a, s, E, k, B;
										local y;
										local C = 1;
										while true do
											if C <= 3 then
												if C <= 1 then
													if C == 1 then
														p, l = D[14136061], D[14467841];
														C = 2;
													end;
												else
													if C <= 2 then
														if C == 2 then
															t = p[5252006];
															C = 3;
														end;
													else
														if C == 3 then
															A, U, n, o = p[7523420], p[8466996], p[3898373], p[10670481];
															C = 4;
														end;
													end;
												end;
											else
												if C <= 4 then
													if C == 4 then
														d = 1;
														C = 5;
													end;
												else
													if C <= 5 then
														if C == 5 then
															y = z[4];
															C = 6;
														end;
													else
														if C == 6 then
															while true do
																local p = d;
																d = d + 1;
																b = t[p];
																g = A[p];
																if b < 0 then
																	b = -b;
																	k = b % 65;
																	E = ((b - k)) / 65;
																	b = k;
																	if E ~= y then
																		y = E;
																		z[4] = E;
																		Pg[v] = E;
																	end;
																end;
																if b <= 39 then
																	if b <= 6 then
																		if b <= 5 then
																			if b <= 2 then
																				if b <= 1 then
																					if b == 1 then
																						K = U[p];
																						z[1] = nil;
																						z[2] = nil;
																						z[3] = nil;
																						r[c] = x;
																						return R[g], R[K];
																					else
																						PK(b);
																					end;
																				else
																					if b == 2 then
																						K = U[p];
																						a = n[p];
																						R[g] = R[K] ^ R[a];
																					else
																						PK(b);
																					end;
																				end;
																			else
																				if b <= 3 then
																					if b == 3 then
																						K = U[p];
																						a = n[p];
																						R[g] = R[K] + R[a];
																					else
																						PK(b);
																					end;
																				else
																					if b <= 4 then
																						if b == 4 then
																							K = U[p];
																							R[g] = not R[K];
																						else
																							PK(b);
																						end;
																					else
																						if b == 5 then
																							K = U[p];
																							a = n[p];
																							R[g] = R[K] > R[a];
																						else
																							PK(b);
																						end;
																					end;
																				end;
																			end;
																		else
																			if b == 6 then
																				K = U[p];
																				R[g] = l[K];
																			else
																				PK(b);
																			end;
																		end;
																	else
																		if b <= 25 then
																			if b <= 21 then
																				if b <= 12 then
																					if b <= 11 then
																						if b <= 8 then
																							if b <= 7 then
																								if b == 7 then
																									R[g] = PT[f];
																								else
																									PK(b);
																								end;
																							else
																								if b == 8 then
																									K = U[p];
																									a = n[p];
																									R[g] = R[K] .. R[a];
																								else
																									PK(b);
																								end;
																							end;
																						else
																							if b <= 9 then
																								if b == 9 then
																									K = U[p];
																									a = n[p];
																									E = PP(R[g]);
																									if E == nil then
																										Pw(DQ .. (ed(R[g]) .. DS), 0);
																									end;
																									R[g] = E;
																									E = PP(R[K]);
																									if E == nil then
																										Pw(DM .. (ed(R[K]) .. DS), 0);
																									end;
																									R[K] = E;
																									E = PP(R[a]);
																									if E == nil then
																										Pw(DT .. (ed(R[a]) .. DS), 0);
																									end;
																									R[a] = E;
																								else
																									PK(b);
																								end;
																							else
																								if b <= 10 then
																									if b == 10 then
																										K = U[p];
																										a = n[p];
																										R[g] = R[K] - R[a];
																									else
																										PK(b);
																									end;
																								else
																									if b == 11 then
																										R[g] = nil;
																									else
																										PK(b);
																									end;
																								end;
																							end;
																						end;
																					else
																						if b == 12 then
																							K = U[p];
																							R[g] = R[K];
																						else
																							PK(b);
																						end;
																					end;
																				else
																					if b <= 16 then
																						if b <= 13 then
																							if b == 13 then
																								K = U[p];
																								a = n[p];
																								s = o[p];
																								E = R[K];
																								if g ~= 0 then
																									R[g] = nil;
																								end;
																								if DX and (E == DX and ((R[a[1]] == nil or R[a[1]] == 1))) then
																									if not z[1] then
																										z[1] = DX(z[2]);
																									end;
																									if s == -1 then
																										R[g] = { [-6431509] = 1, z[1] };
																									elseif s == 2 then
																										R[g], R[g + 1] = z[1], nil;
																									elseif s == 1 then
																										R[g] = z[1];
																									end;
																								else
																									local D = Po[E];
																									local P = D == nil and not Pd[E];
																									if P then
																										z[5] = ((z[5] or 0)) + 1;
																									end;
																									if s == -1 then
																										R[g] = PN(E(R[a[1]], R[a[2]]));
																									elseif s == 2 then
																										R[g], R[g + 1] = E(R[a[1]], R[a[2]]);
																									elseif s == 1 then
																										R[g] = E(R[a[1]], R[a[2]]);
																									else
																										E(R[a[1]], R[a[2]]);
																									end;
																									if P then
																										z[5] = z[5] - 1;
																									end;
																								end;
																							else
																								PK(b);
																							end;
																						else
																							if b <= 14 then
																								if b == 14 then
																									K = U[p];
																									a = n[p];
																									s = o[p];
																									if R[s] ~= R[s] then
																										R[g] = false;
																									elseif R[s] > 0 then
																										R[g] = R[K] <= R[a];
																									else
																										R[g] = R[K] >= R[a];
																									end;
																								else
																									PK(b);
																								end;
																							else
																								if b <= 15 then
																									if b == 15 then
																										z[1] = nil;
																										z[2] = nil;
																										z[3] = nil;
																										r[c] = x;
																										return;
																									else
																										PK(b);
																									end;
																								else
																									if b == 16 then
																										K = U[p];
																										if DX and not z[1] then
																											z[1] = DX(z[2]);
																										end;
																										E = z[1][l[K]];
																										if E == DX then
																											E = PT[Da];
																										elseif E == Di then
																											E = PT[DO];
																										elseif E == Pl then
																											E = PT[Du];
																										elseif E == Pp then
																											E = PT[DG];
																										elseif E == Pq then
																											E = PT[Ds];
																										elseif E == PR then
																											E = PT[DE];
																										elseif E == Pw then
																											E = PT[Dk];
																										elseif E == Pe then
																											E = PT[Dc];
																										end;
																										R[g] = E;
																									else
																										PK(b);
																									end;
																								end;
																							end;
																						end;
																					else
																						if b <= 19 then
																							if b <= 18 then
																								if b <= 17 then
																									if b == 17 then
																										K = U[p];
																										a = n[p];
																										R[g] = R[K][a];
																									else
																										PK(b);
																									end;
																								else
																									if b == 18 then
																										K = U[p];
																										a = n[p];
																										R[g] = R[K] == R[a];
																									else
																										PK(b);
																									end;
																								end;
																							else
																								if b == 19 then
																									K = U[p];
																									a = n[p];
																									if ed(a) == DB then
																										for D = 1, #a, 1 do
																											R[g][(K + D) - 1] = R[a[D]];
																										end;
																									else
																										E = R[a];
																										for D = 1, E[-6431509], 1 do
																											R[g][(K + D) - 1] = E[D];
																										end;
																									end;
																								else
																									PK(b);
																								end;
																							end;
																						else
																							if b <= 20 then
																								if b == 20 then
																									K = U[p];
																									P[g][1] = R[K];
																								else
																									PK(b);
																								end;
																							else
																								if b == 21 then
																									K = U[p];
																									s = o[p];
																									E = R[K];
																									if g ~= 0 then
																										R[g] = nil;
																									end;
																									if DX and E == DX then
																										if not z[1] then
																											z[1] = DX(z[2]);
																										end;
																										if s == -1 then
																											R[g] = { [-6431509] = 1, z[1] };
																										elseif s == 2 then
																											R[g], R[g + 1] = z[1], nil;
																										elseif s == 1 then
																											R[g] = z[1];
																										end;
																									else
																										local D = Po[E];
																										local P = D == nil and not Pd[E];
																										if P then
																											z[5] = ((z[5] or 0)) + 1;
																										end;
																										if s == -1 then
																											R[g] = PN(E());
																										elseif s == 2 then
																											R[g], R[g + 1] = E();
																										elseif s == 1 then
																											R[g] = E();
																										else
																											E();
																										end;
																										if P then
																											z[5] = z[5] - 1;
																										end;
																									end;
																								else
																									PK(b);
																								end;
																							end;
																						end;
																					end;
																				end;
																			else
																				if b <= 22 then
																					if b == 22 then
																						K = U[p];
																						a = n[p];
																						s = o[p];
																						E = R[K];
																						if g ~= 0 then
																							R[g] = nil;
																						end;
																						if DX and (E == DX and ((R[a[1]] == nil or R[a[1]] == 1))) then
																							if not z[1] then
																								z[1] = DX(z[2]);
																							end;
																							if s == -1 then
																								R[g] = { [-6431509] = 1, z[1] };
																							elseif s == 2 then
																								R[g], R[g + 1] = z[1], nil;
																							elseif s == 1 then
																								R[g] = z[1];
																							end;
																						else
																							local D = Po[E];
																							local P = D == nil and not Pd[E];
																							if P then
																								z[5] = ((z[5] or 0)) + 1;
																							end;
																							if s == -1 then
																								R[g] = PN(E(R[a[1]]));
																							elseif s == 2 then
																								R[g], R[g + 1] = E(R[a[1]]);
																							elseif s == 1 then
																								R[g] = E(R[a[1]]);
																							else
																								E(R[a[1]]);
																							end;
																							if P then
																								z[5] = z[5] - 1;
																							end;
																						end;
																					else
																						PK(b);
																					end;
																				else
																					if b <= 24 then
																						if b <= 23 then
																							if b == 23 then
																								K = U[p];
																								if DX and not z[1] then
																									z[1] = DX(z[2]);
																								end;
																								z[1][l[g]] = R[K];
																							else
																								PK(b);
																							end;
																						else
																							if b == 24 then
																								K = U[p];
																								a = n[p];
																								R[g] = R[K] * R[a];
																							else
																								PK(b);
																							end;
																						end;
																					else
																						if b == 25 then
																							R[g] = nil;
																							R[g] = {};
																						else
																							PK(b);
																						end;
																					end;
																				end;
																			end;
																		else
																			if b <= 38 then
																				if b <= 26 then
																					if b == 26 then
																						K = U[p];
																						a = n[p];
																						R[g][R[K]] = R[a];
																					else
																						PK(b);
																					end;
																				else
																					if b <= 31 then
																						if b <= 29 then
																							if b <= 28 then
																								if b <= 27 then
																									if b == 27 then
																										K = U[p];
																										R[g] = -R[K];
																									else
																										PK(b);
																									end;
																								else
																									if b == 28 then
																										K = U[p];
																										a = n[p];
																										R[g] = R[K] <= R[a];
																									else
																										PK(b);
																									end;
																								end;
																							else
																								if b == 29 then
																									K = U[p];
																									E = ((D[9653459] or {}))[K];
																									local e = E[2740438];
																									k = {};
																									if e then
																										for D = 1, #e, 1 do
																											local z = e[D];
																											if z < 0 then
																												k[D] = P[-z];
																											else
																												k[D] = R[z];
																											end;
																										end;
																									end;
																									if DX and not z[1] then
																										z[1] = DX(z[2]);
																									end;
																									R[g] = PB(E, k, z[1]);
																								else
																									PK(b);
																								end;
																							end;
																						else
																							if b <= 30 then
																								if b == 30 then
																									E = R[g];
																									if DX and E == DX then
																										if not z[1] then
																											z[1] = DX(z[2]);
																										end;
																										local D = z[1];
																										z[1] = nil;
																										z[2] = nil;
																										z[3] = nil;
																										r[c] = x;
																										return D;
																									end;
																									if E == z[2] then
																										local P, z = Pf(D);
																										R, e = P, z;
																										d = 1;
																									else
																										if Po[E] == nil and not Pd[E] then
																											z[5] = ((z[5] or 0)) + 1;
																										end;
																										local D = PN(E());
																										z[1] = nil;
																										z[2] = nil;
																										z[3] = nil;
																										r[c] = x;
																										return Dj(D, 1, D[-6431509]);
																									end;
																								else
																									PK(b);
																								end;
																							else
																								if b == 31 then
																									R[g] = nil;
																								else
																									PK(b);
																								end;
																							end;
																						end;
																					else
																						if b <= 34 then
																							if b <= 32 then
																								if b == 32 then
																									K = U[p];
																									E = R[K];
																									R[g] = nil;
																									R[g] = { E };
																								else
																									PK(b);
																								end;
																							else
																								if b <= 33 then
																									if b == 33 then
																										K = U[p];
																										R[g] = R[K][1];
																									else
																										PK(b);
																									end;
																								else
																									if b == 34 then
																										K = U[p];
																										a = n[p];
																										s = o[p];
																										R[g] = R[K] + R[a];
																										R[g] = R[g] - R[s];
																									else
																										PK(b);
																									end;
																								end;
																							end;
																						else
																							if b <= 36 then
																								if b <= 35 then
																									if b == 35 then
																										d = g;
																									else
																										PK(b);
																									end;
																								else
																									if b == 36 then
																										E = R[g];
																										k = ed(E);
																										if k == DR or k == V or k == Dy then
																											Pw(Dv .. (k .. DV), 2);
																										end;
																									else
																										PK(b);
																									end;
																								end;
																							else
																								if b <= 37 then
																									if b == 37 then
																										K = U[p];
																										E = R[g];
																										R[g] = nil;
																										if E then
																											d = K;
																										end;
																									else
																										PK(b);
																									end;
																								else
																									if b == 38 then
																										K = U[p];
																										a = n[p];
																										R[g] = nil;
																									else
																										PK(b);
																									end;
																								end;
																							end;
																						end;
																					end;
																				end;
																			else
																				if b == 39 then
																					K = U[p];
																					a = n[p];
																					s = o[p];
																					if a == 0 then
																						E = R[g] + 1;
																						R[g] = E;
																						if E <= R[K] then
																							d = s;
																						end;
																					else
																						E = R[g] + R[a];
																						R[g] = E;
																						if E ~= E then
 
																						elseif R[a] ~= R[a] then
 
																						elseif R[a] > 0 then
																							if E <= R[K] then
																								d = s;
																							end;
																						else
																							if E >= R[K] then
																								d = s;
																							end;
																						end;
																					end;
																				else
																					PK(b);
																				end;
																			end;
																		end;
																	end;
																else
																	if b <= 55 then
																		if b <= 53 then
																			if b <= 44 then
																				if b <= 43 then
																					if b <= 41 then
																						if b <= 40 then
																							if b == 40 then
																								K = U[p];
																								a = n[p];
																								E = { [-6431509] = 0 };
																								for D, P in PW(K) do
																									E[-6431509] = E[-6431509] + 1;
																									E[E[-6431509]] = R[P];
																								end;
																								if a ~= 0 then
																									k = R[a];
																									for D = 1, k[-6431509], 1 do
																										E[-6431509] = E[-6431509] + 1;
																										E[E[-6431509]] = k[D];
																									end;
																								end;
																								R[g] = E;
																							else
																								PK(b);
																							end;
																						else
																							if b == 41 then
																								K = U[p];
																								E = R[g];
																								R[g] = nil;
																								if not E then
																									d = K;
																								end;
																							else
																								PK(b);
																							end;
																						end;
																					else
																						if b <= 42 then
																							if b == 42 then
																								K = U[p];
																								if DX and not z[1] then
																									z[1] = DX(z[2]);
																								end;
																								R[g] = nil;
																								R[g] = z[1][l[K]];
																							else
																								PK(b);
																							end;
																						else
																							if b == 43 then
																								K = U[p];
																								E, k = R[g], R[K];
																								if DX and (E == DX and ((k[-6431509] == 0 or k[1] == nil or k[1] == 1))) then
																									if not z[1] then
																										z[1] = DX(z[2]);
																									end;
																									local D = z[1];
																									z[1] = nil;
																									z[2] = nil;
																									z[3] = nil;
																									r[c] = x;
																									return D;
																								end;
																								if E == z[2] then
																									local P, z = Pf(D, Dj(k, 1, k[-6431509]));
																									R, e = P, z;
																									d = 1;
																								else
																									if Po[E] == nil and not Pd[E] then
																										z[5] = ((z[5] or 0)) + 1;
																									end;
																									local D = PN(E(Dj(k, 1, k[-6431509])));
																									z[1] = nil;
																									z[2] = nil;
																									z[3] = nil;
																									r[c] = x;
																									return Dj(D, 1, D[-6431509]);
																								end;
																							else
																								PK(b);
																							end;
																						end;
																					end;
																				else
																					if b == 44 then
																						K = U[p];
																						R[g] = #R[K];
																					else
																						PK(b);
																					end;
																				end;
																			else
																				if b <= 48 then
																					if b <= 45 then
																						if b == 45 then
																							z[1] = nil;
																							z[2] = nil;
																							z[3] = nil;
																							r[c] = x;
																							return R[g];
																						else
																							PK(b);
																						end;
																					else
																						if b <= 46 then
																							if b == 46 then
																								K = U[p];
																								a = n[p];
																								R[g] = R[K] ~= R[a];
																							else
																								PK(b);
																							end;
																						else
																							if b <= 47 then
																								if b == 47 then
																									K = U[p];
																									a = n[p];
																									z[1] = nil;
																									z[2] = nil;
																									z[3] = nil;
																									r[c] = x;
																									return R[g], R[K], R[a];
																								else
																									PK(b);
																								end;
																							else
																								if b == 48 then
																									K = U[p];
																									a = n[p];
																									R[g] = R[K] < R[a];
																								else
																									PK(b);
																								end;
																							end;
																						end;
																					end;
																				else
																					if b <= 52 then
																						if b <= 50 then
																							if b <= 49 then
																								if b == 49 then
																									K = U[p];
																									a = n[p];
																									R[g] = R[K] / R[a];
																								else
																									PK(b);
																								end;
																							else
																								if b == 50 then
																									K = U[p];
																									a = n[p];
																									s = o[p];
																									E = R[g];
																									k = R[K];
																									B = R[a];
																									local D, P;
																									if PD and E == PD then
																										D, P = PD(k, B);
																									elseif DX and (E == DX and ((k == nil or k == 1))) then
																										if not z[1] then
																											z[1] = DX(z[2]);
																										end;
																										D, P = z[1], nil;
																									else
																										local R = Po[E];
																										local e = R == nil and not Pd[E];
																										local x;
																										if R ~= nil then
																											x = r[S] or 0;
																											r[S] = x + 2;
																											if r[S] > 1000000 then
																												Pw(DC, 2);
																											end;
																										end;
																										if e then
																											z[5] = ((z[5] or 0)) + 1;
																										end;
																										D, P = E(k, B);
																										if e then
																											z[5] = z[5] - 1;
																										end;
																										if x then
																											r[S] = x;
																										end;
																									end;
																									if D == nil then
																										d = s[1];
																									else
																										R[a] = D;
																										E = s[2];
																										if E < 0 then
																											R[-E] = { D };
																										else
																											R[E] = D;
																										end;
																										E = s[3];
																										if E < 0 then
																											R[-E] = { P };
																										else
																											R[E] = P;
																										end;
																										if s[4] ~= 0 then
																											d = s[4];
																										end;
																									end;
																								else
																									PK(b);
																								end;
																							end;
																						else
																							if b <= 51 then
																								if b == 51 then
																									K = U[p];
																									a = n[p];
																									s = o[p];
																									E = R[K];
																									if g ~= 0 then
																										R[g] = nil;
																									end;
																									if DX and (E == DX and ((R[a[1]] == nil or R[a[1]] == 1))) then
																										if not z[1] then
																											z[1] = DX(z[2]);
																										end;
																										if s == -1 then
																											R[g] = { [-6431509] = 1, z[1] };
																										elseif s == 2 then
																											R[g], R[g + 1] = z[1], nil;
																										elseif s == 1 then
																											R[g] = z[1];
																										end;
																									else
																										local D = Po[E];
																										local P = D == nil and not Pd[E];
																										if P then
																											z[5] = ((z[5] or 0)) + 1;
																										end;
																										if s == -1 then
																											R[g] = PN(E(R[a[1]], R[a[2]], R[a[3]]));
																										elseif s == 2 then
																											R[g], R[g + 1] = E(R[a[1]], R[a[2]], R[a[3]]);
																										elseif s == 1 then
																											R[g] = E(R[a[1]], R[a[2]], R[a[3]]);
																										else
																											E(R[a[1]], R[a[2]], R[a[3]]);
																										end;
																										if P then
																											z[5] = z[5] - 1;
																										end;
																									end;
																								else
																									PK(b);
																								end;
																							else
																								if b == 52 then
																									K = U[p];
																									a = n[p];
																									R[g] = R[K] % R[a];
																								else
																									PK(b);
																								end;
																							end;
																						end;
																					else
																						if b == 53 then
																							K = U[p];
																							R[g] = P[K][1];
																						else
																							PK(b);
																						end;
																					end;
																				end;
																			end;
																		else
																			if b <= 54 then
																				if b == 54 then
																					for D = 1, #g, 1 do
																						R[g[D]] = nil;
																					end;
																				else
																					PK(b);
																				end;
																			else
																				if b == 55 then
																					K = U[p];
																					E = R[g];
																					if DX and (E == DX and ((R[K[1]] == nil or R[K[1]] == 1))) then
																						if not z[1] then
																							z[1] = DX(z[2]);
																						end;
																						local D = z[1];
																						z[1] = nil;
																						z[2] = nil;
																						z[3] = nil;
																						r[c] = x;
																						return D;
																					end;
																					if E == z[2] then
																						local P, z = Pf(D, R[K[1]], R[K[2]]);
																						R, e = P, z;
																						d = 1;
																					else
																						if Po[E] == nil and not Pd[E] then
																							z[5] = ((z[5] or 0)) + 1;
																						end;
																						local D = PN(E(R[K[1]], R[K[2]]));
																						z[1] = nil;
																						z[2] = nil;
																						z[3] = nil;
																						r[c] = x;
																						return Dj(D, 1, D[-6431509]);
																					end;
																				else
																					PK(b);
																				end;
																			end;
																		end;
																	else
																		if b <= 56 then
																			if b == 56 then
																				K = U[p];
																				a = n[p];
																				if g ~= K and g ~= a then
																					R[g] = nil;
																				end;
																				R[g] = R[K][R[a]];
																			else
																				PK(b);
																			end;
																		else
																			if b <= 59 then
																				if b <= 58 then
																					if b <= 57 then
																						if b == 57 then
																							E = R[g];
																							z[1] = nil;
																							z[2] = nil;
																							z[3] = nil;
																							r[c] = x;
																							return Dj(E, 1, E[-6431509]);
																						else
																							PK(b);
																						end;
																					else
																						if b == 58 then
																							K = U[p];
																							E = R[g];
																							if DX and (E == DX and ((R[K[1]] == nil or R[K[1]] == 1))) then
																								if not z[1] then
																									z[1] = DX(z[2]);
																								end;
																								local D = z[1];
																								z[1] = nil;
																								z[2] = nil;
																								z[3] = nil;
																								r[c] = x;
																								return D;
																							end;
																							if E == z[2] then
																								local P, z = Pf(D, R[K[1]]);
																								R, e = P, z;
																								d = 1;
																							else
																								if Po[E] == nil and not Pd[E] then
																									z[5] = ((z[5] or 0)) + 1;
																								end;
																								local D = PN(E(R[K[1]]));
																								z[1] = nil;
																								z[2] = nil;
																								z[3] = nil;
																								r[c] = x;
																								return Dj(D, 1, D[-6431509]);
																							end;
																						else
																							PK(b);
																						end;
																					end;
																				else
																					if b == 59 then
																						K = U[p];
																						a = n[p];
																						E = R[g];
																						if E == nil then
																							k = R[K];
																							B = R[a];
																							if ed(k) == DB or ed(k) == V or ed(k) == DI then
																								Pw(DZ .. (B .. (DF .. ed(k))), 2);
																							end;
																						end;
																					else
																						PK(b);
																					end;
																				end;
																			else
																				if b <= 60 then
																					if b == 60 then
																						K = U[p];
																						a = n[p];
																						s = o[p];
																						E, k = R[K], R[a];
																						if g ~= 0 then
																							R[g] = nil;
																						end;
																						if DX and (E == DX and ((k[-6431509] == 0 or k[1] == nil or k[1] == 1))) then
																							if not z[1] then
																								z[1] = DX(z[2]);
																							end;
																							if s == -1 then
																								R[g] = { [-6431509] = 1, z[1] };
																							elseif s == 1 then
																								R[g] = z[1];
																							end;
																						else
																							local D = Po[E] == nil and not Pd[E];
																							local P, e;
																							if Po[E] ~= nil then
																								P = r[S] or 0;
																								e = k[-6431509];
																								r[S] = P + e;
																								if r[S] > 1000000 then
																									Pw(DC, 2);
																								end;
																							end;
																							if D then
																								z[5] = ((z[5] or 0)) + 1;
																							end;
																							if s == -1 then
																								R[g] = PN(E(Dj(k, 1, k[-6431509])));
																							elseif s == 1 then
																								R[g] = E(Dj(k, 1, k[-6431509]));
																							else
																								E(Dj(k, 1, k[-6431509]));
																							end;
																							if D then
																								z[5] = z[5] - 1;
																							end;
																							if P then
																								r[S] = P;
																							end;
																						end;
																					else
																						PK(b);
																					end;
																				else
																					if b <= 62 then
																						if b <= 61 then
																							if b == 61 then
																								K = U[p];
																								E = R[g];
																								if DX and (E == DX and ((R[K[1]] == nil or R[K[1]] == 1))) then
																									if not z[1] then
																										z[1] = DX(z[2]);
																									end;
																									local D = z[1];
																									z[1] = nil;
																									z[2] = nil;
																									z[3] = nil;
																									r[c] = x;
																									return D;
																								end;
																								if E == z[2] then
																									local P, z = Pf(D, R[K[1]], R[K[2]], R[K[3]]);
																									R, e = P, z;
																									d = 1;
																								else
																									if Po[E] == nil and not Pd[E] then
																										z[5] = ((z[5] or 0)) + 1;
																									end;
																									local D = PN(E(R[K[1]], R[K[2]], R[K[3]]));
																									z[1] = nil;
																									z[2] = nil;
																									z[3] = nil;
																									r[c] = x;
																									return Dj(D, 1, D[-6431509]);
																								end;
																							else
																								PK(b);
																							end;
																						else
																							if b == 62 then
																								K = U[p];
																								a = n[p];
																								R[g] = R[K] >= R[a];
																							else
																								PK(b);
																							end;
																						end;
																					else
																						if b <= 63 then
																							if b == 63 then
																								K = U[p];
																								R[g][1] = R[K];
																							else
																								PK(b);
																							end;
																						else
																							if b == 64 then
																								R[g] = e;
																							else
																								PK(b);
																							end;
																						end;
																					end;
																				end;
																			end;
																		end;
																	end;
																end;
															end;
															C = 0;
														end;
													end;
												end;
											end;
											if C == 0 then
												break;
											end;
										end;
									end;
									local Pv;
									local PV;
									local PC = 1;
									while true do
										if PC <= 22 then
											if PC <= 11 then
												if PC <= 5 then
													if PC <= 2 then
														if PC <= 1 then
															if PC == 1 then
																o = e;
																PC = 2;
															end;
														else
															if PC == 2 then
																d, f, b, g, K, a, s, E, k, c, S, B, y, v, V, C, F, i, j, DD, DP, Dw, Dz, DW, Dq, DR, De, Dr, Dx, Dp, Dl, Dt, DA, DU, Dn, DN, Do, Dd, Df, DJ, Dh, DL, Db, Dg, DK, Da, DO, Du, DY, DG, DH, Dm, Ds, DE, Dk, Dc, DQ, DS, DM, DT, DB, Dy, Dv, DV, DC, DI, DZ, DF = o[1], o[2], o[3], o[4], o[5], o[6], o[7], o[8], o[9], o[10], o[11], o[12], o[13], o[14], o[15], o[16], o[17], o[18], o[19], o[20], o[21], o[22], o[23], o[24], o[25], o[26], o[27], o[28], o[29], o[30], o[31], o[32], o[33], o[34], o[35], o[36], o[37], o[38], o[39], o[40], o[41], o[42], o[43], o[44], o[45], o[46], o[47], o[48], o[49], o[50], o[51], o[52], o[53], o[54], o[55], o[56], o[57], o[58], o[59], o[60], o[61], o[62], o[63], o[64], o[65], o[66], o[67], o[68];
																PC = 3;
															end;
														end;
													else
														if PC <= 3 then
															if PC == 3 then
																DX, Di = P, R;
																PC = 4;
															end;
														else
															if PC <= 4 then
																if PC == 4 then
																	Dj = r or I[d];
																	PC = 5;
																end;
															else
																if PC == 5 then
																	PD = Q;
																	PC = 6;
																end;
															end;
														end;
													end;
												else
													if PC <= 8 then
														if PC <= 6 then
															if PC == 6 then
																PP, Pw = n, x;
																PC = 7;
															end;
														else
															if PC <= 7 then
																if PC == 7 then
																	Pz, PW = t, J;
																	PC = 8;
																end;
															else
																if PC == 8 then
																	Pq, PR = M, MR;
																	PC = 9;
																end;
															end;
														end;
													else
														if PC <= 9 then
															if PC == 9 then
																Pe = Y;
																PC = 10;
															end;
														else
															if PC <= 10 then
																if PC == 10 then
																	Pr = oj;
																	PC = 11;
																end;
															else
																if PC == 11 then
																	Px = I and I[f];
																	PC = 12;
																end;
															end;
														end;
													end;
												end;
											else
												if PC <= 16 then
													if PC <= 13 then
														if PC <= 12 then
															if PC == 12 then
																Pp = G;
																PC = 13;
															end;
														else
															if PC == 13 then
																Pl = m or Z;
																PC = 14;
															end;
														end;
													else
														if PC <= 14 then
															if PC == 14 then
																Pt = H and H[b];
																PC = 15;
															end;
														else
															if PC <= 15 then
																if PC == 15 then
																	PA = I[g];
																	PC = 16;
																end;
															else
																if PC == 16 then
																	PU = Pp and Pp[K];
																	PC = 17;
																end;
															end;
														end;
													end;
												else
													if PC <= 19 then
														if PC <= 17 then
															if PC == 17 then
																Pn = Pp and Pp[a];
																PC = 18;
															end;
														else
															if PC <= 18 then
																if PC == 18 then
																	Po = l({}, { [E] = k });
																	PC = 19;
																end;
															else
																if PC == 19 then
																	Pd = {};
																	PC = 20;
																end;
															end;
														end;
													else
														if PC <= 20 then
															if PC == 20 then
																PJ = { [c] = 0, [S] = 0 };
																PC = 21;
															end;
														else
															if PC <= 21 then
																if PC == 21 then
																	Ph = l({}, { [E] = k });
																	PC = 22;
																end;
															else
																if PC == 22 then
																	PL = DX and DX(1) or z or h;
																	PC = 23;
																end;
															end;
														end;
													end;
												end;
											end;
										else
											if PC <= 33 then
												if PC <= 27 then
													if PC <= 24 then
														if PC <= 23 then
															if PC == 23 then
																Pb = (PU and PU(1, B)) or y;
																PC = 24;
															end;
														else
															if PC == 24 then
																__Prometheus0x5b_line_state = { [v] = 1 };
																PC = 25;
															end;
														end;
													else
														if PC <= 25 then
															if PC == 25 then
																Pg = __Prometheus0x5b_line_state;
																PC = 26;
															end;
														else
															if PC <= 26 then
																if PC == 26 then
																	__Prometheus0x5b_map_error = function(D)
																			local P;
																			local z;
																			local R = I.unpack or vj;
																			local function e(...)
																				return { n = u("#", ...), ... };
																			end;
																			local function r(P, R)
																				if P > 67293.5 then
																					if P > 86467 then
																						if P == 89331 then
																							R = D:gsub(C, F, 1);
																							return 83603, R;
																						end;
																					else
																						if P == 83603 then
																							if R == D then
																								z = e(D);
																								return nil, R;
																							end;
																							return 50984, R;
																						end;
																					end;
																				else
																					if P > 31029.5 then
																						if P == 50984 then
																							z = e(Pb .. (i .. (Pg[v] .. (j .. (oj(Pg[DD]) .. (DP .. R))))));
																							return nil, R;
																						end;
																					else
																						if P == 11075 then
																							if ed(D) ~= V then
																								z = e(D);
																								return nil, R;
																							end;
																							return 89331, R;
																						end;
																					end;
																				end;
																			end;
																			local x = 11075;
																			while x do
																				x, P = r(x, P);
																			end;
																			if z then
																				return R(z, 1, z.n);
																			end;
																		end;
																	PC = 27;
																end;
															else
																if PC == 27 then
																	PT = {
																			[Da] = PG,
																			[DO] = PH,
																			[Du] = Pm,
																			[DY] = Pm,
																			[DG] = l({ [K] = PS, [a] = PM, [DH] = PS }, { [Dm] = Pp }),
																			[Ds] = Pk,
																			[DE] = Pc,
																			[Dk] = Ps,
																			[Dc] = PE,
																			[f] = PY,
																		};
																	PC = 28;
																end;
															end;
														end;
													end;
												else
													if PC <= 30 then
														if PC <= 28 then
															if PC == 28 then
																Pd[PT[Da]] = true;
																PC = 29;
															end;
														else
															if PC <= 29 then
																if PC == 29 then
																	Pd[PT[DO]] = true;
																	PC = 30;
																end;
															else
																if PC == 30 then
																	Pd[PT[Du]] = true;
																	PC = 31;
																end;
															end;
														end;
													else
														if PC <= 31 then
															if PC == 31 then
																Pd[PT[DY]] = true;
																PC = 32;
															end;
														else
															if PC <= 32 then
																if PC == 32 then
																	Pd[PT[Ds]] = true;
																	PC = 33;
																end;
															else
																if PC == 33 then
																	Pd[PT[DE]] = true;
																	PC = 34;
																end;
															end;
														end;
													end;
												end;
											else
												if PC <= 39 then
													if PC <= 36 then
														if PC <= 34 then
															if PC == 34 then
																Pd[PT[Dk]] = true;
																PC = 35;
															end;
														else
															if PC <= 35 then
																if PC == 35 then
																	Pd[PT[Dc]] = true;
																	PC = 36;
																end;
															else
																if PC == 36 then
																	Pd[PT[f]] = true;
																	PC = 37;
																end;
															end;
														end;
													else
														if PC <= 37 then
															if PC == 37 then
																Pd[PT[DG]] = true;
																PC = 38;
															end;
														else
															if PC <= 38 then
																if PC == 38 then
																	Pd[PT[DG][K]] = true;
																	PC = 39;
																end;
															else
																if PC == 39 then
																	Pd[PT[DG][a]] = true;
																	PC = 40;
																end;
															end;
														end;
													end;
												else
													if PC <= 42 then
														if PC <= 40 then
															if PC == 40 then
																Pd[PT[DG][DH]] = true;
																PC = 41;
															end;
														else
															if PC <= 41 then
																if PC == 41 then
																	Pf = function(D, ...)
																			local P;
																			local z;
																			local R;
																			local e;
																			local r;
																			local x = I.unpack or vj;
																			local function p(...)
																				return { n = u("#", ...), ... };
																			end;
																			local function l(P, z, R, e, x, ...)
																				if 56087 > P then
																					if P > 43402 then
																						if P == 52596 then
																							if not D[14504425] and R <= 3 then
																								e = PA and PA(D[11953363] or 0) or {};
																								if R == 0 then
																									r = p(e);
																									return nil, z, R, e, x, ...;
																								end;
																								local P, l, t = ...;
																								local A = z[1];
																								if A < 0 then
																									e[-A] = { P };
																								else
																									e[A] = P;
																								end;
																								if R >= 2 then
																									local D = z[2];
																									if D < 0 then
																										e[-D] = { l };
																									else
																										e[D] = l;
																									end;
																								end;
																								if R == 3 then
																									local D = z[3];
																									if D < 0 then
																										e[-D] = { t };
																									else
																										e[D] = t;
																									end;
																								end;
																							else
																								local P = PN(...);
																								e = PA and PA(D[11953363] or 0) or {};
																								for D = 1, R, 1 do
																									local R = z[D];
																									local r = P[D];
																									if R < 0 then
																										e[-R] = { r };
																									else
																										e[R] = r;
																									end;
																								end;
																								x = { [-6431509] = 0 };
																								if D[14504425] then
																									local D = R + 1;
																									if P[-6431509] > R then
																										x[-6431509] = P[-6431509] - R;
																									end;
																									for z = 1, x[-6431509], 1 do
																										x[z] = P[(D + z) - 1];
																									end;
																								end;
																								P = nil;
																							end;
																							return 34208, z, R, e, x, ...;
																						end;
																					else
																						if P == 34208 then
																							r = p(e, x);
																							return nil, z, R, e, x, ...;
																						end;
																					end;
																				else
																					if 70689 > P then
																						if P == 59578 then
																							z = D[14437437];
																							return 81800, z, R, e, x, ...;
																						end;
																					else
																						if P == 81800 then
																							R = z and #z or 0;
																							return 52596, z, R, e, x, ...;
																						end;
																					end;
																				end;
																			end;
																			local t = 59578;
																			while t do
																				t, P, z, R, e = l(t, P, z, R, e, ...);
																			end;
																			if r then
																				return x(r, 1, r.n);
																			end;
																		end;
																	PC = 42;
																end;
															else
																if PC == 42 then
																	PB = function(D, P, z)
																			local R;
																			local e;
																			local r = I.unpack or vj;
																			local function x(...)
																				return { n = u("#", ...), ... };
																			end;
																			local function p(r)
																				if 50607.5 > r then
																					if r == 40734 then
																						if DX and Di then
																							R = function(...)
																									local z;
																									local e;
																									local r;
																									local x, p;
																									local l;
																									local t = I.unpack or vj;
																									local function A(...)
																										return { n = u("#", ...), ... };
																									end;
																									local function U(z, e, r, x, p, t, ...)
																										if z > 60043.5 then
																											if z < 68132.5 then
																												if 64475.5 > z then
																													if z == 64088 then
																														e[c] = r + 1;
																														return 36227, e, r, x, p, t, ...;
																													end;
																												else
																													if z > 65254.5 then
																														if z == 65646 then
																															e = Pa();
																															return 55999, e, r, x, p, t, ...;
																														end;
																													else
																														if z == 64863 then
																															x[1] = false;
																															return 51937, e, r, x, p, t, ...;
																														end;
																													end;
																												end;
																											else
																												if z < 74819.5 then
																													if z == 70619 then
																														x[3] = D;
																														return 2290, e, r, x, p, t, ...;
																													end;
																												else
																													if z < 88841.5 then
																														if z == 79020 then
																															if not x then
																																x = {};
																																e[r + 1] = x;
																															end;
																															return 64863, e, r, x, p, t, ...;
																														end;
																													else
																														if z == 98663 then
																															l = A(Py(D, P, x, p, t, e, r));
																															return nil, e, r, x, p, t, ...;
																														end;
																													end;
																												end;
																											end;
																										else
																											if 39653.5 > z then
																												if z > 5119 then
																													if z > 22087.5 then
																														if z == 36227 then
																															p, t = Pf(D, ...);
																															return 98663, e, r, x, p, t, ...;
																														end;
																													else
																														if z == 7948 then
																															x = e[r + 1];
																															return 79020, e, r, x, p, t, ...;
																														end;
																													end;
																												else
																													if z == 2290 then
																														x[4] = nil;
																														return 43080, e, r, x, p, t, ...;
																													end;
																												end;
																											else
																												if z < 47508.5 then
																													if z == 43080 then
																														x[5] = nil;
																														return 64088, e, r, x, p, t, ...;
																													end;
																												else
																													if z < 53968 then
																														if z == 51937 then
																															x[2] = R;
																															return 70619, e, r, x, p, t, ...;
																														end;
																													else
																														if z == 55999 then
																															r = e[c];
																															return 7948, e, r, x, p, t, ...;
																														end;
																													end;
																												end;
																											end;
																										end;
																									end;
																									local n = 65646;
																									while n do
																										n, z, e, r, x, p = U(n, z, e, r, x, p, ...);
																									end;
																									if l then
																										return t(l, 1, l.n);
																									end;
																								end;
																							if z ~= PL then
																								Di(R, z);
																							end;
																						else
																							R = function(...)
																									local e;
																									local r;
																									local x;
																									local p, l;
																									local t;
																									local A = I.unpack or vj;
																									local function U(...)
																										return { n = u("#", ...), ... };
																									end;
																									local function n(e, r, x, p, l, A, ...)
																										if 39546 > e then
																											if e < 33255 then
																												if e < 14750 then
																													if e == 8737 then
																														p[3] = D;
																														return 43966, r, x, p, l, A, ...;
																													end;
																												else
																													if e < 26204 then
																														if e == 20763 then
																															p = r[x + 1];
																															return 41177, r, x, p, l, A, ...;
																														end;
																													else
																														if e == 31645 then
																															p[1] = z;
																															return 81528, r, x, p, l, A, ...;
																														end;
																													end;
																												end;
																											else
																												if e < 36375.5 then
																													if e == 34865 then
																														r = Pa();
																														return 37915, r, x, p, l, A, ...;
																													end;
																												else
																													if 37900.5 > e then
																														if e == 37886 then
																															t = U(Py(D, P, p, l, A, r, x));
																															return nil, r, x, p, l, A, ...;
																														end;
																													else
																														if e == 37915 then
																															x = r[c];
																															return 20763, r, x, p, l, A, ...;
																														end;
																													end;
																												end;
																											end;
																										else
																											if e < 56399 then
																												if e < 42571.5 then
																													if e == 41177 then
																														if not p then
																															p = {};
																															r[x + 1] = p;
																														end;
																														return 31645, r, x, p, l, A, ...;
																													end;
																												else
																													if 45390.5 > e then
																														if e == 43966 then
																															p[4] = nil;
																															return 65983, r, x, p, l, A, ...;
																														end;
																													else
																														if e == 46815 then
																															l, A = Pf(D, ...);
																															return 37886, r, x, p, l, A, ...;
																														end;
																													end;
																												end;
																											else
																												if e < 73755.5 then
																													if e == 65983 then
																														p[5] = nil;
																														return 87290, r, x, p, l, A, ...;
																													end;
																												else
																													if e < 84409 then
																														if e == 81528 then
																															p[2] = R;
																															return 8737, r, x, p, l, A, ...;
																														end;
																													else
																														if e == 87290 then
																															r[c] = x + 1;
																															return 46815, r, x, p, l, A, ...;
																														end;
																													end;
																												end;
																											end;
																										end;
																									end;
																									local o = 34865;
																									while o do
																										o, e, r, x, p, l = n(o, e, r, x, p, l, ...);
																									end;
																									if t then
																										return A(t, 1, t.n);
																									end;
																								end;
																						end;
																						return 60481;
																					end;
																				else
																					if r > 76893 then
																						if r == 93305 then
																							e = x(R);
																							return nil;
																						end;
																					else
																						if r == 60481 then
																							Po[R] = D;
																							return 93305;
																						end;
																					end;
																				end;
																			end;
																			local l = 40734;
																			while l do
																				l = p(l);
																			end;
																			if e then
																				return r(e, 1, e.n);
																			end;
																		end;
																	PC = 43;
																end;
															end;
														end;
													else
														if PC <= 43 then
															if PC == 43 then
																Pv = DX and DX(1) or z or h;
																PC = 44;
															end;
														else
															if PC <= 44 then
																if PC == 44 then
																	PV = PB(D[1], {}, Pv);
																	PC = 45;
																end;
															else
																if PC == 45 then
																	return PV(...);
																end;
															end;
														end;
													end;
												end;
											end;
										end;
										if PC == 0 then
											break;
										end;
									end;
								end))(d({
									{
										{ 0x35, 7, 11 },
										{ 0x35, 0X2F, 0x18 },
										{ 69, 0X853ed2, 24 },
										{ 18, 0x1, 15 },
										{ 70, 6, 0X1 },
										{
											0X53,
											3892265,
											35,
											0x1,
										},
										{ 0X9, 0X17, R[z(P(-0x2340), 0X830f58b98AF)] },
										{ 0x47, 0X2, 0X7 },
										{
											0x23,
											0X4,
											62,
											0x1,
										},
										{ 0XE, 0X3, 0x10 },
										{ 0X59, 1, 1 },
										{
											26,
											1,
											60,
											0x1,
										},
										{ 71, 0X4, 0x10 },
										{ 0X1e, 0X2, 0xf },
										{ 0x4B, 2, 0X63 },
										{ 59, 0x1, 4 },
										{ 85, 4, 5 },
										{ 0X45, 14136061, R[z(P(-9048), 34928120710183)] },
										{ 0x35, 0xf, 13 },
										{ 9, 11, 0X4 },
										{
											0X8,
											8,
											1,
											1,
										},
										{ 1, 1, 5 },
										{ 0X49, 0X2, 7 },
										{ 0X3c, 0X2, 0x7 },
										{
											0xF,
											5,
											0X32,
											1,
										},
										{ 0x3D, 0x4, 0 },
										{ 0x28, 0x3, 0X1 },
										{
											0X50,
											1,
											33,
											1,
										},
										{ 9, 7, R[z(P(-9029), 0X43ca68b6574)] },
										{ 4, 0xDD51E9, true },
										{ 0x15, 2, 0x1 },
										{
											0x12,
											6,
											44,
											0X1,
										},
										{ 50, 0x2, 0x7 },
										{
											8,
											18,
											0X24,
											0x1,
										},
										{ 53, 0x1C, 0X15 },
										{ 0XA, 1, 0 },
										{ 30, 0X4, 0x8 },
										{ 0X2D, 1, 0x1 },
										{
											0X8,
											0XF,
											19,
											1,
										},
										{ 0x39, 1, 0X5 },
										{ 84, 0x4, 8 },
										{ 0x59, 3, 2 },
										{
											8,
											0xD,
											27,
											1,
										},
										{
											0X12,
											3,
											0x54,
											0X1,
										},
										{ 0X37, 14136061, R[z(P(-9044), 23783711227092)] },
										{ 4, 14136061, R[z(P(-9083), 27261966951979)] },
										{ 53, 0XB, 0XC },
										{
											0x8,
											10,
											0x4e,
											1,
										},
										{
											0X8,
											0Xe,
											0X18,
											1,
										},
										{ 0x2F, 1, 1 },
										{ 0x1F, 1, 1 },
										{ 22, 0Xf, 19 },
										{ 85, 0x1, 1 },
										{ 48, 0X1, 0X18 },
										{ 84, 0X1, 65 },
										{ 4, 8732370, 0xf },
										{ 9, 10, 3 },
										{
											15,
											8,
											80,
											1,
										},
										{ 49, 0X1, 0x2 },
										{ 5, 4, 0x1 },
										{ 50, 3, 0X1 },
										{
											0x41,
											2,
											0x58,
											0X1,
										},
										{ 0x46, 0X4, 0X7 },
										{ 9, 0Xe, R[z(P(-0x234F), 18417930092663)] },
										{ 0x53, 0XD7B2fd, R[z(P(-8998), 0x1541E4d76D66)] },
										{ 53, 0x2b, 0x17 },
										{ 0x46, 5, 7 },
										{ 35, 0X2, 4 },
										{ 0Xc, 0x4, 0X5 },
									},
									{
										{ 79, 0X2, 2 },
										{ 69, 0Xb664d3, 0X5 },
										{ 0X9, 0X16, R[z(P(-0x233D), 5061620492471)] },
										{
											0X31,
											6,
											0x14,
											0x1,
										},
										{ 0X4e, 2, 0XB },
										{ 51, 11953363, 0x5 },
										{
											23,
											0X5,
											11,
											0X1,
										},
										{ 63, 1, 1 },
										{ 60, 0x3, 0X1 },
										{
											8,
											0X9,
											86,
											1,
										},
										{ 11, 0x4, 0 },
										{ 68, 0X4, 5 },
										{
											64,
											0x4,
											10,
											0x1,
										},
										{ 0x35, 0X2, 0x2 },
										{ 0X17, 1, 7 },
										{ 0xe, 0X7, 110 },
										{
											15,
											6,
											7,
											0x1,
										},
										{
											35,
											6,
											29,
											0x1,
										},
										{ 0X9, 0X18, R[z(P(-9005), 11032618505406)] },
										{
											0X45,
											0XDcC301,
											0x4d,
											1,
										},
										{ 0XE, 5, 119 },
										{
											49,
											3,
											0x5,
											1,
										},
										{ 54, 0X3, 10 },
										{ 0X9, 9, 2 },
										{
											0X8,
											1,
											0x29,
											0x1,
										},
										{ 0x4C, 1, 0X1 },
										{ 10, 4, -1 },
										{ 0XE, 0X2, 5 },
										{ 0x9, 18, R[z(P(-0X2329), 29173741423314)] },
										{ 16, 0X1, 0x1 },
										{ 0x43, 0x1, 0x5 },
										{ 5, 0X1, 65 },
										{ 0x46, 3, 1 },
										{ 0x3e, 0x3, 0X5 },
										{
											18,
											8,
											0x27,
											1,
										},
										{ 0X5, 7, 1 },
										{ 0x3D, 0x1, 0X1 },
										{ 0X2f, 3, 0 },
										{
											0X53,
											14467841,
											32,
											0x1,
										},
										{ 0x9, 0x5, R[z(P(-0x2334), 0X1BaB7BE8e648)] },
										{
											0x1D,
											1,
											37,
											1,
										},
										{ 77, 1, R[z(P(-9047), 29160404476488)] },
										{ 0x9, 12, R[z(P(-0X2369), 0Xa3350aC67A6)] },
										{
											8,
											19,
											0x6,
											1,
										},
										{ 82, 0X6, 0x2 },
										{
											88,
											3892265,
											0X31,
											1,
										},
										{ 0x3e, 0x2, 0X1 },
										{ 88, 14136061, R[z(P(-0X234A), 2344261729365)] },
										{
											0X23,
											0X8,
											56,
											0x1,
										},
										{
											44,
											1,
											0x26,
											1,
										},
										{ 22, 1, 16 },
										{ 0X35, 0x5, 0XA },
										{ 0X3c, 1, 0x1 },
										{ 25, 0x4, 0X5 },
										{ 0X37, 0xdD51E9, true },
										{ 54, 0x2, 9 },
										{ 0x59, 0x4, 0 },
										{ 0x44, 0x3, 2 },
										{ 84, 0x3, 16 },
										{ 30, 1, 7 },
										{
											49,
											0X5,
											0x2f,
											1,
										},
										{
											0X23,
											0x3,
											0X52,
											1,
										},
										{ 53, 82, 29 },
										{ 0x3A, 0X1, 0x3 },
										{
											8,
											3,
											0X34,
											0X1,
										},
										{ 5, 6, 0X1 },
										{
											0X8,
											16,
											0X39,
											1,
										},
										{ 3, 0x2, 0X6 },
									},
									{
										{
											8,
											2,
											42,
											1,
										},
										{
											0x17,
											0X3,
											0x19,
											1,
										},
										{ 0XA, 2, 1 },
										{ 0x46, 1, 65 },
										{ 0X2d, 0X5, 0X4 },
										{ 0x5, 2, 0x5 },
										{ 0X9, 16, R[z(P(-0X2361), 7804181481907)] },
										{ 0x9, 0x4, R[z(P(-0X234e), 10833231782776)] },
										{ 11, 3, 0x4 },
										{ 34, 1, 0x6 },
										{
											55,
											14467841,
											9,
											0X1,
										},
										{ 0X35, 3, 0X6 },
										{
											0x12,
											5,
											30,
											0x1,
										},
										{
											0x4,
											3892265,
											18,
											1,
										},
										{ 0X54, 7, 9 },
										{ 24, 1, 0xD },
										{
											0x40,
											0x8,
											0X1C,
											0X1,
										},
										{ 33, 0X2, 7 },
										{ 47, 0x2, 1 },
										{ 0x9, 13, 0 },
										{
											0X11,
											1,
											83,
											1,
										},
										{ 0xC, 0X3, 4 },
										{ 88, 8732370, 0X6 },
										{
											0x27,
											0X1,
											68,
											0X1,
										},
										{ 9, 0X11, R[z(P(-0X2349), 8293894319294)] },
										{ 0x3C, 4, 10 },
										{ 81, 1, 9 },
										{
											17,
											0x2,
											4,
											0x1,
										},
										{
											4,
											14467841,
											21,
											0x1,
										},
										{
											8,
											0X14,
											0X51,
											0x1,
										},
										{ 23, 0x2, 3 },
										{ 0X34, 2, 5 },
										{
											51,
											0X29D0d6,
											43,
											0x1,
										},
										{ 52, 1, 7 },
										{
											72,
											0x1,
											0x37,
											1,
										},
										{ 0x47, 0x1, 0X1 },
										{ 66, 0X1, 0x9 },
										{ 0x35, 0x34, 25 },
										{ 74, 0x2, 0XC },
										{ 0X21, 0X5, 3 },
										{ 0X49, 0X1, 0Xc },
										{ 82, 3, 0x10 },
										{ 0x37, 0XB664d3, 0xF },
										{ 53, 26, 0x13 },
										{ 51, 0x853ed2, 0X5 },
										{ 9, 0x13, R[z(P(-9071), 13459540124164)] },
										{ 0x10, 2, 0X1 },
										{
											35,
											0X7,
											0XC,
											1,
										},
										{ 0X2B, 1, 0x3 },
										{ 68, 5, 0x1 },
										{
											0x17,
											0x6,
											46,
											0X1,
										},
										{
											15,
											4,
											61,
											1,
										},
										{
											0x40,
											5,
											75,
											0X1,
										},
										{ 86, 0x1, 0XC },
										{ 0x4b, 0x4, 0x5a },
										{ 82, 0X5, 0x5 },
										{
											0XF,
											0X7,
											0x43,
											0x1,
										},
										{ 9, 0x15, R[z(P(-9036), 0x17D288B2D894)] },
										{
											65,
											0x1,
											51,
											1,
										},
										{
											0x33,
											0x3B6429,
											15,
											1,
										},
										{ 9, 6, R[z(P(-9006), 0X1D210e1fE83e)] },
										{ 0x52, 0X7, 0X1 },
										{ 0X15, 0X1, 0 },
										{ 0X9, 0x2, R[z(P(-9068), 17876055305200)] },
										{ 0x57, 0X4, 17 },
										{ 0X58, 0xB664D3, 0x1 },
										{ 0x29, 0X1, 0X3 },
										{ 0x44, 2, 0x7 },
									},
									{
										{ 54, 4, 11 },
										{ 0X28, 0X1, 0x4 },
										{
											0X40,
											6,
											0X8,
											1,
										},
										{
											17,
											0X3,
											69,
											0x1,
										},
										{ 0x19, 3, 1 },
										{ 0x32, 0X1, 0x7 },
										{ 0xE, 1, 0X41 },
										{
											88,
											0X29D0d6,
											0x3A,
											1,
										},
										{ 0X52, 1, 0X41 },
										{ 4, 11953363, 7 },
										{ 57, 0x3, 8 },
										{ 0X9, 0x8, 0X1 },
										{ 0X3, 1, 0Xd },
										{
											18,
											0X4,
											85,
											1,
										},
										{ 0xE, 0X6, 35 },
										{ 0x23, 1, 11 },
										{ 0XB, 1, 0x5 },
										{ 0X20, 1, R[z(P(-8996), 30237015547381)] },
										{ 0x36, 0x5, 12 },
										{ 0xa, 0x3, 0 },
										{ 70, 0x7, 0X1 },
										{
											83,
											0X934CD3,
											0X41,
											1,
										},
										{ 83, 8732370, 0X2 },
										{ 0x9, 1, 0Xa },
										{
											8,
											5,
											54,
											0X1,
										},
										{ 25, 5, 0x4 },
										{
											0XF,
											3,
											0x46,
											0x1,
										},
										{ 0x53, 0xB664d3, 5 },
										{ 0X9, 0x3, 5 },
										{ 5, 0X5, 0x1 },
										{ 53, 0X63, 0x1E },
										{ 0X3d, 3, 5 },
										{
											0X8,
											0XC,
											66,
											1,
										},
										{
											55,
											0X3b6429,
											64,
											0x1,
										},
										{ 45, 2, 7 },
										{ 54, 0x1, 0X8 },
										{ 0X55, 0X2, 0x1 },
										{
											28,
											1,
											71,
											0X1,
										},
										{ 0X3e, 0x1, 0X2 },
										{ 0x4a, 0x1, 0x5 },
										{ 0X20, 0X2, R[z(P(-0x231D), 20049738170360)] },
										{ 27, 1, 11 },
										{
											0x2,
											0X1,
											0X57,
											0x1,
										},
										{ 0X16, 0x5, 17 },
										{ 6, 1, 10 },
										{ 19, 0x1, 8 },
										{ 0X57, 0x3, 1 },
										{
											49,
											0x7,
											0x22,
											1,
										},
										{
											8,
											17,
											74,
											1,
										},
										{ 0X4E, 0X1, 4 },
										{ 0X35, 1, 0X1 },
										{ 0x57, 2, 7 },
										{ 0x35, 25, 15 },
										{
											56,
											1,
											0x2d,
											0X1,
										},
										{ 37, 0X1, 5 },
										{ 0x4F, 1, 0x1 },
										{
											83,
											14437437,
											31,
											1,
										},
										{ 0X19, 7, 0x1 },
										{ 0X47, 5, 3 },
										{ 25, 2, 0x5 },
										{
											0X23,
											5,
											0x28,
											1,
										},
										{ 0X37, 0X853Ed2, 0X1 },
										{ 51, 0xd7b2fd, R[z(P(-0x234b), 1987030695587)] },
										{ 89, 0x2, 0x1 },
										{ 11, 2, 0x4 },
										{ 0xf, 0X2, 3 },
										{ 0Xd, 0x2, 0xA },
										{ 0x51, 2, 11 },
									},
									{
										{ 25, 0X6, 0X4 },
										{ 9, 0xF, R[z(P(-9040), 0x1e28835dC47b)] },
										{ 0X6, 0x2, 0xf },
										{ 30, 3, 8 },
										{ 71, 3, 2 },
										{ 0x3C, 0x5, 0X2 },
										{ 82, 2, 5 },
										{
											49,
											0X4,
											16,
											0X1,
										},
										{
											8,
											0X7,
											73,
											0x1,
										},
										{ 0x24, 0x1, 10 },
										{ 0X19, 0x1, 65 },
										{
											0x17,
											8,
											2,
											1,
										},
										{
											51,
											14437437,
											0x4C,
											0X1,
										},
										{ 16, 3, 0 },
										{ 84, 0X2, 5 },
										{ 40, 0X2, 4 },
										{ 0Xc, 0X8, 6 },
										{ 0X40, 0x2, 7 },
										{ 0X16, 0X6, 0X12 },
										{ 85, 0x3, 0 },
										{
											23,
											7,
											0X30,
											1,
										},
										{ 86, 0x2, 5 },
										{ 45, 4, 0X15 },
										{ 33, 1, 0X1 },
										{ 84, 6, 9 },
										{ 0X35, 81, 0X1C },
										{ 18, 0X2, 5 },
										{
											64,
											7,
											0X35,
											0x1,
										},
										{ 61, 0x2, 1 },
										{ 75, 3, 15 },
										{
											0x45,
											14437437,
											79,
											1,
										},
										{ 87, 0x5, 0X3 },
										{ 70, 2, 0X5 },
										{ 0X32, 4, 0 },
										{ 0X10, 0x4, 0 },
										{ 0X35, 0x4B, 0X1b },
										{
											0x33,
											14467841,
											0X3F,
											0X1,
										},
										{ 0x2F, 4, 0 },
										{
											0x8,
											0XB,
											0XD,
											1,
										},
										{
											64,
											3,
											14,
											0x1,
										},
										{ 0X48, 0X2, 0x567187 },
										{
											0X31,
											8,
											26,
											0X1,
										},
										{ 45, 3, 1 },
										{
											8,
											0x4,
											0x3b,
											0x1,
										},
										{ 87, 0x1, 1 },
										{
											0X8,
											6,
											3,
											1,
										},
										{ 62, 4, 0 },
										{ 9, 0x14, -0x1 },
										{ 82, 4, 0x5 },
										{ 84, 0x5, 16 },
										{ 68, 1, 0x1 },
										{ 0xd, 1, 0x9 },
										{
											55,
											9653459,
											17,
											0X1,
										},
										{ 0x31, 2, 2 },
										{ 75, 1, 0X10 },
										{
											0X45,
											0x3b6429,
											0X17,
											0X1,
										},
										{ 33, 3, 0X1 },
										{ 0XF, 1, 0Xa },
										{ 0x5, 0x3, 1 },
										{ 0XC, 1, 3 },
										{
											0X12,
											0X7,
											0X16,
											0x1,
										},
										{ 19, 2, 0XC },
										{ 14, 0X4, 0x24 },
										{ 57, 2, 0xC },
										{
											0x17,
											4,
											0X59,
											0X1,
										},
										{ 0x28, 0X4, 0 },
										{ 0x40, 0x1, 0X6D },
										{ 0X21, 0x4, 16 },
									},
								}, 0x59, 72), T, T() or _ENV, L, vj or I[R[z(P(-0X2343), 0Xd6F734eDD5D)]], w, q, O, u, X, { [0X1] = u(R[z(P(-9004), 0X2e7146e36D4)], ...), ... }, AD, ...);
							end;
						end;
					end;
				end;
			end;
			if f == 0 then
				break;
			end;
		end;
	end, a = function(P)
		return function(z)
			setfenv(P[D], setmetatable(z, { __index = _G }));
			return function(...)
				return P[D](...);
			end;
		end;
	end }):a())({
	h = _G,
	Y = assert,
	H = coroutine,
	G = debug,
	w = error,
	T = getfenv,
	q = getmetatable,
	J = ipairs,
	Z = load,
	m = loadstring,
	N = math,
	X = newproxy,
	Q = next,
	M = pcall,
	u = select,
	L = setfenv,
	O = setmetatable,
	W = string,
	I = table,
	AD = tonumber,
	oj = tostring,
	ed = type,
	vj = unpack,
	MR = xpcall,
}))(...);