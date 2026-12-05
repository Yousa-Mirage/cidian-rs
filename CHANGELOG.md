# cidian-rs 0.2.0

该版本修复了一些解析问题，并且大幅提高了词典解析性能。

- 功能：新增 `cidian::parse` 和 `cidian::parse_file`，按 `Format` 分派到对应解析器
- 功能：`Format` 新增 `ALL`、`as_str`、`from_path` 和 `FromStr` 实现
- 修复：QPYD 声明的解压大小超过 deflate 最大压缩比时直接报错，避免小文件触发巨量内存分配
- 修复：QPYD 词条编码为空时，`Entry::code` 现在是空列表，而不是包含一个空字符串的列表
- 性能：SCEL、QCEL、BDICT 和 BCD 解析时按已校验的词条数预分配内存
- 性能：UTF-16 文本解码时一次性预留 UTF-8 所需容量，避免字符串反复扩容
- 性能：SCEL 和 QCEL 按已知音节数预留编码列表容量
- 重构：SCEL 和 QCEL 共用头部、元数据、拼音表和词组表的解析代码

# cidian-rs 0.1.1

将项目重命名为 `cidian-rs`

# cidian-rs 0.1.0

首个公开版本，提供中文输入法词库的统一解析接口。

- 支持多种类型词库解析
  - 搜狗细胞词库（SCEL）
  - QQ 拼音细胞词库（QCEL）
  - QQ 拼音分类词库（QPYD）
  - 百度桌面分类词库（BDICT）
  - 百度手机分类词库（BCD）
- 增加单元测试与集成测试
- 增加覆盖四类解析器最大真实 fixture 的 benchmark
- 增加函数文档
