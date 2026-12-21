import io, sys
src = r"winble/src/lib.rs"
new = r"scripts/newlink.rs.txt"
lines = io.open(src, encoding="utf-8").read().split("\n")
# 校验边界（1-based 144 = "    pub struct Link {"，350 = 关闭 impl Link 的 "    }"）
assert lines[143].strip() == "pub struct Link {", lines[143]
assert lines[349].strip() == "}", lines[349]
body = io.open(new, encoding="utf-8").read().rstrip("\n").split("\n")
if body[-1].strip() == "}":
    body = body[:-1]          # 末尾多余的一层花括号由原文件第 350 行提供不了（我们把它一起替换掉）
body = body[:-1]              # 去掉 scripts 文本末尾关闭 impl 的那一行，由下面统一补
body.append("    }")          # impl Link 的收尾
out = lines[:143] + body + lines[350:]
io.open(src, "w", encoding="utf-8", newline="\n").write("\n".join(out))
print("replaced", 350-144+1, "lines with", len(body))
