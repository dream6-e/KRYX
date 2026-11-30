# 源码怎么来的

`src/` 是 `Ironbrew 1.zip` 里的源码树，**已包含 ＫＹＸ 水印改动**，直接编辑即可。
没有再维护补丁文件 —— 以前每次改都要重新对齐 `.patch` 行号，那是纯粹的负担。

## 在哪些地方改过

对照原始 zip，只有两个文件被改：

| 文件 | 改动 |
|---|---|
| `Obfuscation/VM/Generator.cs` | `KYX_WATERMARK` / `KYX_SEED_ADJUST` 常量；写端密文首字节 `-142`；水印前置到 Base85 流；括号级别自适应（下限 3） |
| `Obfuscation/VM/VMTemplate.cs` | `decodeAscii85Noise` 开头 9 字节守卫；`decryptRollingCx` 种子读取 `(raw[1]+142)%256` |

想复核的话，解压 zip 直接 `diff -r` 就能看到，只有这两处。

## 要换成别版本的 IronBrew 源码时

```bash
# 1. 解压新源码到临时目录
unzip -q 'Ironbrew 1.zip' -d /tmp/new

# 2. 把上面两处改动手工搬过去（或者用旧版 src 做 diff 参考）
diff -u /tmp/old/IronBrew1/Obfuscation/VM/Generator.cs \
        /tmp/old/IronBrew1/Obfuscation/VM/VMTemplate.cs

# 3. 覆盖 src/
rm -rf ironbrew1-linux/src/IronBrew1
cp -a "/tmp/new/Ironbrew 1/IronBrew1" ironbrew1-linux/src/

# 4. 验证
bash ironbrew1-linux/bootstrap.sh --test
```

**注意**：`bootstrap.sh` 的 `verify-inputs.sh` 会校验 `Ironbrew 1.zip` 的 sha256。
如果你换了 zip，记得更新 `vendor/CHECKSUMS.sha256` 里那一行，否则会在第一步就被拒绝。

## 为什么不放补丁

补丁的价值是「上游更新后还能自动重放」。但这里的上游是仓库里那个固定 sha256 的 zip，
永远不会变 —— 重放机制等于零收益，只留下行号漂移和「补丁应用失败」的噪音。
