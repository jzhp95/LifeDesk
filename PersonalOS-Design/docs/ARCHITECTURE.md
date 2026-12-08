# 架构设计

## 运行拓扑
```
Windows 11 / Tauri desktop process
  WebView2: Vue + Router + Pinia + UI
       | typed invoke IPC (no HTTP listener)
  Rust commands -> application use cases -> domain rules
       | repositories / transaction boundary
  SQLite (SQLx) + attachments + backups + OS integration
```

## 推荐目录（实现时生成）
```
src/app/                 shell, router, providers
src/shared/              components, types, formatting, IPC
src/features/<module>/   pages, components, api, stores, tests
src-tauri/src/core/      error, clock, money, db, paths, security
src-tauri/src/modules/<module>/  commands, service, domain, repository
src-tauri/src/infra/     backup, scheduler, notifications, file IO
src-tauri/migrations/   numbered forward migrations
```

核心依赖方向 domain <- application <- adapters；领域无 Tauri/SQLite 依赖。简单 CRUD 不必机械拆四层；财务、贷款、投资逻辑单独测试。模块通过用例接口访问其他模块，避免直接跨模块修改表。跨账户/交易操作由同一事务协调。UI 只持有视图状态，数据库为事实来源，成功写入后重新读取。

## IPC 合同
示例 `account_list({filter})`、`account_create({name, type, currency, openingMinor})`、`finance_post({kind, postings, occurredOn, idempotencyKey})`、`backup_create({destinationToken})`。统一 camelCase DTO，金额 i64 若可能超 JS 安全整数则字符串传输。错误 `{code,message,fieldErrors?,retryable?}`；UI 不展示堆栈；文件选择只允许经对话框选取路径，并在核心校验。命令白名单和最小 capabilities；禁止远程页面 invoke。

## 数据、任务与事件
数据库启用 FK，每连接设置 busy timeout，WAL 在本地磁盘使用，单写入事务并处理 busy。使用稳定 ID、UTC 时间戳、当地业务日期与 IANA 时区。日历由各模块的来源 ID 生成投影，唯一键(source_type,source_id,occurrence_key)。重复任务按本地日历规则生成 occurrence，月末不足日期采用最后一天（需确认），记录执行结果与去重键。启动时补偿遗漏，通知失败不阻止业务持久化，关机不承诺实时提醒。

## 应用安全和升级
仅本地窗口，CSP 禁止远程脚本；不开放 shell/任意文件权限。应用数据根与安装目录分离，防路径穿越、符号链接逃逸、导入巨文件。更新流程先校验备份，再 migration；失败回滚事务或恢复备份并提示。生产版本禁用 devtools（按实际发布配置）。不保存完整卡号/CVV/支付密码。可选 Windows DPAPI 或系统密钥库保存 API token；SQLite 默认不加密，不能声称已加密。建议 BitLocker 和系统账户锁屏。

## 性能目标（待实测）
1万流水筛选 p95 <300ms（目标，不是实测）；列表分页、索引、图表按月聚合，长 IO 放后台线程，避免阻塞 UI。首版启动目标 3 秒内（实机确定）。避免加载全部附件/历史行情。
