# 原型使用说明

- `standalone.html` 是单文件预览版（CSS 和 JS 内联），直接双击；不需要网络。
- `index.html`、`style.css`、`app.js` 是便于 Codex 读取与修改的源文件。同步修改后应重新生成 standalone.html。
- 15 个页面、浅深色、折叠导航、模块搜索、表格筛选、新增/编辑、待办完成、日历切换、演示导出及重置可交互。
- 所有指标、日期与记录为虚构示例；新增/编辑仅存于内存，刷新即丢失。指标卡与财务图表为静态演示，不重新计算。设置开机启动、通知只是交互示意。未实现实际备份、数据库、Windows API、投资及贷款算法。
- 容器 Chromium 限制 file:// 导航，验收以相同 HTML/CSS/JS 内联加载的方式执行；在实际 Windows 双击预览仍待验证。
- 如需重跑演示测试：安装 Python playwright 与 Chromium，执行 `python tests/check_prototype.py`（可选设置环境变量 CHROMIUM_PATH）。测试覆盖原型，不代表生产应用通过。
