# 运行、发布与维护

开发：Mac 安装 Node/pnpm、Rust stable、Xcode Command Line Tools（核验官方当前要求）；Windows 安装 MSVC C++ Build Tools、WebView2、Rust x64 toolchain、Node/pnpm。先验证最小 Tauri shell，再接数据库。Windows 构建不应仅凭 Mac 交叉编译假定成功。

CI 建议：pull request 运行 JS/Rust lint/typecheck/tests；Windows runner 运行构建、适用 E2E、上传 EXE/MSI 和 SHA256；私有仓库与签名证书密钥管理单独配置。正式签名、SmartScreen 与安装权限需要实测，不默认承诺免警告。发布版本含 changelog、migration version、已知问题、下载哈希。

手工验收：干净 Windows 用户安装→启动→录入虚构账户→关闭/重启→导出备份→升级→恢复→卸载（保留数据）→重新安装读取。确认路径含中文、空格，长路径提示，非管理员运行。备份恢复前不要操作真实资料，先使用测试目录。

使用时：数据存本地，开机时才运行。应用退出无任务执行；托盘存活时才可提醒。每月检查备份可恢复，定期另存离线盘。
