# cidian-rs 0.2.0

- QPYD 声明的解压大小超过 deflate 最大压缩比时直接报错，避免小文件触发巨量内存分配

# cidian-rs 0.1.1

- 将项目重命名为 `cidian-rs`

# cidian-rs 0.1.0

首个公开版本，提供中文输入法词库的统一解析接口。

### 新增

- 支持多种类型词库解析
  - 搜狗细胞词库（SCEL）
  - QQ 拼音细胞词库（QCEL）
  - QQ 拼音分类词库（QPYD）
  - 百度桌面分类词库（BDICT）
  - 百度手机分类词库（BCD）
- 增加单元测试与集成测试
- 增加覆盖四类解析器最大真实 fixture 的 benchmark
- 增加函数文档
