# Tasks

## 1. 数据库迁移（0004）

- [x] 1.1 编写 `src-tauri/migrations/0004_life.sql`（创建 `subscriptions`、`tax_records`、`tax_policies`、`vehicles`、`vehicle_events`、`health_metrics`、`health_records` 表及默认个税政策种子），编写集成测试验证 `0001 -> 0004` 连续迁移成功。

## 2. 订阅管理（SUB-01）

- [x] 2.1 在 `src-tauri/src/modules/subscriptions/` 实现订阅 CRUD、年度成本折算与幂等续费提醒补偿（不自动扣款），编写单元测试与集成测试验证 `T06`、`T07`，并在前端替换 `src/features/subscriptions/SubscriptionsPage.vue`。

## 3. 个税记录与政策模拟（TAX-01）

- [x] 3.1 在 `src-tauri/src/modules/tax/` 实现个税记录、版本化政策参数管理与年度汇算模拟（显式返回政策版本号），编写 `Decimal` 税率单元测试，并在前端替换 `src/features/tax/TaxPage.vue`。

## 4. 车辆费用与油耗（CAR-01）

- [x] 4.1 在 `src-tauri/src/modules/vehicles/` 实现车辆档案、加油/维保/保险/年检事件、有效里程百公里油耗计算与到期提醒补偿，编写边界测试（含非递增/缺失里程跳过），并在前端替换 `src/features/vehicles/VehiclesPage.vue`。

## 5. 健康指标与离线导出（HEALTH-01）

- [x] 5.1 在 `src-tauri/src/modules/health/` 实现健康指标 CRUD、时序记录查询与防公式注入 CSV/JSON 离线导出，编写集成测试验证 `T14`（无网络正常），并在前端替换 `src/features/health/HealthPage.vue`。

## 6. 阶段集成验证与进度同步

- [x] 6.1 运行全量质量门禁（`pnpm lint`、`pnpm typecheck`、`pnpm test`、`pnpm build`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`），记录结果并更新 [PROGRESS.md](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/docs/PROGRESS.md)。
