// examples/attack/keyderiv_bruteforce.c
// -----------------------------------------------------------------------------
// 仅用于评估 examples/stream_cipher 的密钥空间；本分支没有构建系统，手动 gcc 即可。
//
// 它把「修复前」的密钥派生（key = f(32 位 seed)）1:1 移植到 C：
//   * 当时（commit 337bbcb）与 Luau 侧逐字节一致：种子 0xbeef / 12345 / 0xdeadbeef /
//     0x12345678 派生的 32 字节密钥完全相同 —— 也就是“别的语言学不来”这条不成立；
//     真正的门槛只有“种子是不是够宽”。
//   * 实测 0.64 M 候选/秒（单核，含 deriveKey + 256 字节洗牌 + 1 字节密钥流）；
//     2^32 全空间 ≈ 1.9 小时/核。
//
// 用法：
//   gcc -O2 -march=native -pthread -o attack keyderiv_bruteforce.c
//   ./attack keys                                       # 打印 4 个种子的密钥（与 Luau 对照）
//   ./attack bench 4194304                              # 吞吐
//   ./attack make 0x1f3a2c15 0x4b 0x52                  # 由种子+明文出密文前两字节
//   ./attack mtsearch 0xcf 0x4b 0xe8 0x52 536870912     # 2 字节过滤，搜 [0,2^29)
//   ./attack searchhex e92d3622ac96 4b5259582d54 134217728   # 6 字节过滤（唯一命中）
//
// 修复后（key 由整条熵向量派生）这条路径不再适用：那正是修它的原因。
// -----------------------------------------------------------------------------
// 仅用于评估 examples/stream_cipher 的密钥空间：把「密钥派生」1:1 移植到 C 并做枚举。
#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <pthread.h>

static inline uint32_t rotl32(uint32_t x, int n) { return (x << n) | (x >> (32 - n)); }
static inline uint32_t rotr32(uint32_t x, int n) { return (x >> n) | (x << (32 - n)); }

static inline uint32_t mul32(uint32_t a, uint32_t b) {
    uint32_t alo = a & 0xFFFF, ahi = a >> 16, blo = b & 0xFFFF, bhi = b >> 16;
    uint32_t lo = alo * blo;
    uint32_t mid = (alo * bhi + ahi * blo) & 0xFFFF;
    return lo + mid * 65536u;
}

typedef struct { uint32_t s; } Xs;
static inline uint32_t xs_next(Xs *x) {
    uint32_t s = x->s;
    s ^= s << 13; s ^= s >> 17; s ^= s << 5;
    x->s = s; return s;
}

static inline uint32_t mix(int id, uint32_t s, uint32_t i) {
    switch (id) {
    case 1: return (s ^ rotl32(s, 7)) + i;
    case 2: return rotr32(s, 11) + mul32(i + 1, 2654435761u);
    case 3: return mul32(s, 0x85EBCA6Bu) ^ (i << 13);
    case 4: return s + rotl32(s, 17) + 0x6D2B79F5u;
    case 5: return (s >> 3) ^ mul32(s + i, 2246822519u);
    case 6: return rotl32(s, 5) - mul32(s, 374761393u) - i;
    }
    return s;
}

static void derive_key(uint32_t seed, uint8_t key[32]) {
    Xs r = { seed ^ 0xA5A5A5A5u };
    int picks[6];
    for (int i = 0; i < 6; i++) picks[i] = (int)(xs_next(&r) % 6u) + 1;
    uint32_t s = seed;
    for (int pass = 0; pass < 4; pass++) {
        for (int i = 1; i <= 32; i++) {
            s = mix(picks[(i - 1) % 6], s, (uint32_t)(i + pass * 32));
            s = rotl32(s, 5) + 0x9E3779B9u + (uint32_t)i;
            key[i - 1] = (uint8_t)((s ^ (s >> 16)) & 0xFF);
        }
    }
}

static void make_sbox(const uint8_t key[32], uint8_t sbox[256]) {
    uint32_t h = 0x1B873593u;
    for (int i = 0; i < 32; i++) {
        h ^= key[i];
        h = mul32(h, 0x01000193u);
        h = h + rotl32(h, 13);
        h ^= h >> 15;
    }
    Xs r = { h ? h : 0x9E3779B9u };
    for (int i = 0; i < 256; i++) sbox[i] = (uint8_t)i;
    for (int i = 255; i > 0; i--) {
        uint32_t j = xs_next(&r) % (uint32_t)(i + 1);
        uint8_t t = sbox[i]; sbox[i] = sbox[j]; sbox[j] = t;
    }
}

typedef struct { uint32_t w0, w1, w2, pos; } State;

static void init_state(const uint8_t key[32], State *st) {
    uint32_t s = 0x9E3779B9u;
    for (int i = 1; i <= 32; i++) s = rotl32(s, 3) + key[i - 1] * 0x01000193u + (uint32_t)i;
    st->w0 = s; st->w1 = s ^ 0x85EBCA6Bu; st->w2 = rotl32(s, 11) ^ 0xC2B2AE35u; st->pos = 0;
}

static uint8_t turn(State *st, const uint8_t sbox[256], const uint8_t key[32], int rounds) {
    uint32_t w0 = st->w0, w1 = st->w1, w2 = st->w2, pos = st->pos;
    for (int r = 1; r <= rounds; r++) {
        uint32_t idx = (w2 ^ mul32(pos * 8u + (uint32_t)r, 0x9E3779B1u)) & 0xFF;
        w0 = w0 + sbox[idx] + key[(pos + (uint32_t)r) % 32u];
        w0 = rotl32(w0, 7);
        w1 ^= mul32(w0, 0x85EBCA6Bu);
        w1 = rotl32(w1, 13) + w2;
        w2 = w2 + (w1 ^ rotl32(w0, 17)) + 0x6D2B79F5u;
        w2 = rotl32(w2, 11);
    }
    st->w0 = w0; st->w1 = w1; st->w2 = w2; st->pos = pos + 1;
    return (uint8_t)(sbox[(w0 + w1 + w2 + st->pos) & 0xFF] ^ (((w1 >> 24) ^ (w2 >> 8)) & 0xFF));
}

static void key_hex(uint32_t seed, char out[65]) {
    uint8_t key[32];
    derive_key(seed, key);
    for (int i = 0; i < 32; i++) sprintf(out + i * 2, "%02x", key[i]);
    out[64] = 0;
}

// 生成已知明文对应的密文前两字节（等价于 Luau 侧 Cipher:encrypt 的前两字节）
static void make_pair(uint32_t seed, uint8_t p1, uint8_t p2, uint8_t *c1, uint8_t *c2) {
    uint8_t key[32], sbox[256]; State st;
    derive_key(seed, key);
    make_sbox(key, sbox);
    init_state(key, &st);
    *c1 = (uint8_t)(turn(&st, sbox, key, 8) ^ p1);
    *c2 = (uint8_t)(turn(&st, sbox, key, 8) ^ p2);
}

typedef struct {
    unsigned long long lo, hi;
    uint8_t c1, p1, c2, p2;
    unsigned long long hits;
    uint32_t first;
} Job;

static void *search_worker(void *arg) {
    Job *j = (Job *)arg;
    uint8_t key[32], sbox[256]; State st;
    for (unsigned long long s = j->lo; s < j->hi; s++) {
        derive_key((uint32_t)s, key);
        make_sbox(key, sbox);
        init_state(key, &st);
        if ((uint8_t)(turn(&st, sbox, key, 8) ^ j->c1) != j->p1) continue;
        init_state(key, &st);
        turn(&st, sbox, key, 8u);
        if ((uint8_t)(turn(&st, sbox, key, 8) ^ j->c2) != j->p2) continue;
        j->hits++;
        if (j->hits == 1) j->first = (uint32_t)s;
    }
    return NULL;
}

// 多字节过滤：searchhex <密文hex> <明文hex> <hi>
// 逐字节比对，长度越长越唯一；命中即整段密钥确定。
typedef struct {
    const uint8_t *ct, *pt;
    int len;
    unsigned long long lo, hi;
    unsigned long long hits;
    uint32_t first;
} HexJob;

static void *hex_worker(void *arg) {
    HexJob *j = (HexJob *)arg;
    uint8_t key[32], sbox[256]; State st;
    for (unsigned long long s = j->lo; s < j->hi; s++) {
        derive_key((uint32_t)s, key);
        make_sbox(key, sbox);
        init_state(key, &st);
        int ok = 1;
        for (int b = 0; b < j->len; b++) {
            if ((uint8_t)(turn(&st, sbox, key, 8) ^ j->ct[b]) != j->pt[b]) { ok = 0; break; }
        }
        if (!ok) continue;
        j->hits++;
        if (j->hits == 1) j->first = (uint32_t)s;
    }
    return NULL;
}


int main(int argc, char **argv) {
    if (argc >= 3 && strcmp(argv[1], "makehex") == 0) {
        uint32_t seed = (uint32_t)strtoul(argv[2], 0, 0);
        const char *pth = argc > 3 ? argv[3] : "4b5259582d54";
        int len = (int)strlen(pth) / 2;
        uint8_t key[32], sbox[256]; State st;
        derive_key(seed, key);
        make_sbox(key, sbox);
        init_state(key, &st);
        printf("seed=0x%08x pt=%s -> ct=", seed, pth);
        for (int i = 0; i < len; i++) {
            char b[3] = { pth[i * 2], pth[i * 2 + 1], 0 };
            printf("%02x", (uint8_t)(turn(&st, sbox, key, 8) ^ (uint8_t)strtoul(b, NULL, 16)));
        }
        printf("\n");
        return 0;
    }

    if (argc >= 3 && strcmp(argv[1], "make") == 0) {
        uint32_t seed = (uint32_t)strtoul(argv[2], 0, 0);
        uint8_t p1 = argc > 3 ? (uint8_t)strtoul(argv[3], 0, 0) : 0x4B;
        uint8_t p2 = argc > 4 ? (uint8_t)strtoul(argv[4], 0, 0) : 0x52;
        uint8_t c1, c2;
        make_pair(seed, p1, p2, &c1, &c2);
        printf("seed=0x%08x p=(0x%02x,0x%02x) -> c=(0x%02x,0x%02x)\n", seed, p1, p2, c1, c2);
        return 0;
    }

    if (argc >= 5 && strcmp(argv[1], "searchhex") == 0) {
        const char *cth = argv[2], *pth = argv[3];
        int len = (int)strlen(cth) / 2;
        if ((int)strlen(pth) / 2 < len) len = (int)strlen(pth) / 2;
        uint8_t ct[32], pt[32];
        for (int i = 0; i < len; i++) {
            char b[3] = { cth[i * 2], cth[i * 2 + 1], 0 };
            ct[i] = (uint8_t)strtoul(b, NULL, 16);
            char c[3] = { pth[i * 2], pth[i * 2 + 1], 0 };
            pt[i] = (uint8_t)strtoul(c, NULL, 16);
        }
        unsigned long long hi = strtoull(argv[4], 0, 0), half = hi / 2;
        HexJob jobs[2];
        for (int i = 0; i < 2; i++) {
            jobs[i].ct = ct; jobs[i].pt = pt; jobs[i].len = len;
            jobs[i].lo = i ? half : 0;
            jobs[i].hi = i ? hi : half;
            jobs[i].hits = 0; jobs[i].first = 0;
        }
        clock_t t0 = clock();
        pthread_t th[2];
        for (int i = 0; i < 2; i++) pthread_create(&th[i], NULL, hex_worker, &jobs[i]);
        for (int i = 0; i < 2; i++) pthread_join(th[i], NULL);
        double el = (double)(clock() - t0) / CLOCKS_PER_SEC;
        unsigned long long hits = jobs[0].hits + jobs[1].hits;
        uint32_t first = jobs[0].hits ? jobs[0].first : jobs[1].first;
        printf("searchhex [0,%llu) len=%d: wall %.1f s, %.2f M cand/s, hits=%llu, seed=0x%08x\n",
               hi, len, el, (double)hi / el / 1e6, hits, first);
        return 0;
    }

    if (argc >= 7 && strcmp(argv[1], "mtsearch") == 0) {
        Job jobs[2];
        uint8_t c1 = (uint8_t)strtoul(argv[2], 0, 0), p1 = (uint8_t)strtoul(argv[3], 0, 0);
        uint8_t c2 = (uint8_t)strtoul(argv[4], 0, 0), p2 = (uint8_t)strtoul(argv[5], 0, 0);
        unsigned long long hi = strtoull(argv[6], 0, 0);
        unsigned long long half = hi / 2;
        clock_t t0 = clock();
        for (int i = 0; i < 2; i++) {
            jobs[i].lo = i ? half : 0;
            jobs[i].hi = i ? hi : half;
            jobs[i].c1 = c1; jobs[i].p1 = p1; jobs[i].c2 = c2; jobs[i].p2 = p2;
            jobs[i].hits = 0; jobs[i].first = 0;
        }
        pthread_t th[2];
        for (int i = 0; i < 2; i++) pthread_create(&th[i], NULL, search_worker, &jobs[i]);
        for (int i = 0; i < 2; i++) pthread_join(th[i], NULL);
        double el = (double)(clock() - t0) / CLOCKS_PER_SEC;
        unsigned long long hits = jobs[0].hits + jobs[1].hits;
        uint32_t first = jobs[0].hits ? jobs[0].first : jobs[1].first;
        printf("mtsearch [0,%llu): wall %.1f s, %.2f M cand/s total, hits=%llu, seed=0x%08x\n",
               hi, el, (double)hi / el / 1e6, hits, first);
        return 0;
    }

    if (argc >= 2 && strcmp(argv[1], "keys") == 0) {
        uint32_t seeds[] = { 0xBEEFu, 12345u, 0xDEADBEEFu, 0x12345678u };
        for (int i = 0; i < 4; i++) {
            char h[65]; key_hex(seeds[i], h);
            printf("0x%08x %s\n", seeds[i], h);
        }
        return 0;
    }

    // 基准：每候选 = deriveKey + sbox + 1 字节密钥流（与 Luau 侧同口径）
    if (argc >= 2 && strcmp(argv[1], "bench") == 0) {
        unsigned long long n = argc >= 3 ? strtoull(argv[2], 0, 10) : 1u << 20;
        uint8_t key[32], sbox[256]; State st;
        clock_t t0 = clock();
        volatile uint32_t acc = 0;
        for (unsigned long long s = 0; s < n; s++) {
            derive_key((uint32_t)s, key);
            make_sbox(key, sbox);
            init_state(key, &st);
            acc += turn(&st, sbox, key, 8);
        }
        double el = (double)(clock() - t0) / CLOCKS_PER_SEC;
        printf("bench: %llu candidates in %.3f s -> %.2f M cand/s (%.3f us each), acc=%u\n",
               n, el, n / el / 1e6, el / (double)n * 1e6, acc);
        printf("       2^32 candidates ~ %.2f h on 1 core, ~ %.1f min on 8 cores\n",
               el / (double)n * 4294967296.0 / 3600.0, el / (double)n * 4294967296.0 / 60.0 / 8);
        return 0;
    }

    // 爆破：attack <c1> <p1> <c2> <p2> <lo> <hi>
    if (argc >= 7 && strcmp(argv[1], "search") == 0) {
        uint8_t c1 = (uint8_t)strtoul(argv[2], 0, 0), p1 = (uint8_t)strtoul(argv[3], 0, 0);
        uint8_t c2 = (uint8_t)strtoul(argv[4], 0, 0), p2 = (uint8_t)strtoul(argv[5], 0, 0);
        unsigned long long lo = strtoull(argv[6], 0, 0), hi = strtoull(argv[7], 0, 0);
        uint8_t key[32], sbox[256]; State st;
        unsigned long long hits = 0; uint32_t first = 0;
        clock_t t0 = clock();
        for (unsigned long long s = lo; s < hi; s++) {
            derive_key((uint32_t)s, key);
            make_sbox(key, sbox);
            init_state(key, &st);
            if ((uint8_t)(turn(&st, sbox, key, 8) ^ c1) != p1) continue;
            init_state(key, &st);
            turn(&st, sbox, key, 8);
            if ((uint8_t)(turn(&st, sbox, key, 8) ^ c2) != p2) continue;
            hits++; if (hits == 1) first = (uint32_t)s;
        }
        double el = (double)(clock() - t0) / CLOCKS_PER_SEC;
        printf("search [%llu, %llu): %.2f s, %.2f M cand/s, hits=%llu, first seed=0x%08x\n",
               lo, hi, el, (double)(hi - lo) / el / 1e6, hits, first);
        return 0;
    }

    fprintf(stderr, "usage: %s keys | bench [n] | search c1 p1 c2 p2 lo hi\n", argv[0]);
    return 2;
}
