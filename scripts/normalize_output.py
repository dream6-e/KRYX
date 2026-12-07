#!/usr/bin/env python3
"""把非确定性内容归一化，便于比对混淆前后的输出。

处理的都是“本来就不可能逐字节相等”的东西：
  * [STR_ENCRYPT] 标记：IronBrew2 会把带这个前缀的字符串当成待加密常量，
    解密后前缀自然消失（ConstantEncryption.cs）。
  * 0x... 指针地址、table: 0x... 之类的地址。
  * 计时输出（Time: / Total Time: / CPU seconds ... / time:）。
  * 报错里的 文件名:行号（混淆后文件变成 out.lua，行号也变了）。
"""
import re
import sys


def normalize(text: str) -> str:
    text = text.replace("[STR_ENCRYPT]", "")
    text = re.sub(r"0x[0-9a-fA-F]+", "0xADDR", text)
    text = re.sub(r"((?:Total )?Time:|time:|CPU seconds[^:\t]*:)[ \t]*[0-9]+(?:\.[0-9]+)?[a-zA-Z]*",
                  r"\1 <time>", text)
    text = re.sub(r"[\w./\\-]+\.lua:\d+", "FILE:LINE", text)
    return text


if __name__ == "__main__":
    sys.stdout.write(normalize(sys.stdin.read()))
