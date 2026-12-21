# 追踪与合并官方上游（xinkyle/Voconly）

本仓库 fork 自 [xinkyle/Voconly](https://github.com/xinkyle/Voconly)。  
`.upstream-revision` 记录**上次已合入的官方 `main` 提交 SHA**，便于对照「官方新了什么」。

## 远程

```bash
# 若尚未添加
git remote add upstream https://github.com/xinkyle/Voconly.git

git remote -v
# origin   → DDZH-DEV/Voconly（我们的仓库）
# upstream → xinkyle/Voconly（官方）
```

建议禁止误推官方：

```bash
git remote set-url --push upstream DISABLE
```

## 查看官方比我们多了哪些提交

```bash
git fetch upstream

# 官方有、我们还没有
git log --oneline HEAD..upstream/main

# 我们有、官方没有（分叉自有改动）
git log --oneline upstream/main..HEAD
```

不依赖本地 fetch 时，用 GitHub Compare：

- https://github.com/xinkyle/Voconly/compare/DDZH-DEV:main...xinkyle:main

也可对照 `.upstream-revision` 与 [官方 main 最新 commit](https://github.com/xinkyle/Voconly/commits/main) 是否一致。

一键检查（只检查、不合并）：

```powershell
powershell -NoProfile -File .github/check-upstream.ps1
```

## 推荐合并流程（保留两边优点）

1. **先拉取官方** — `git fetch upstream`
2. **在干净工作区合并** — `git merge upstream/main`  
   （已发布过的 `main` 用 merge，不要 rebase 改写历史。）
3. **冲突时取舍原则**
   - **保留本叉**：鼠标键场景、文本替换、鼠标按住说话、麦克风权限/Windows 设置、Vulkan CI 等自有修复
   - **吸收官方**：键盘长按 PTT、历史搜索、Custom Base URL、多屏药丸、Windows 文本插入/`text_input` 等
   - 两边都改同一文件时：按功能块手工拼，不要整文件选一边覆盖
4. **更新追踪标记** — 把官方当前 `main` SHA 写入 `.upstream-revision`
5. **版本与说明** — 递增 `package.json` / `src-tauri/Cargo.toml`，并在 `CHANGELOG.md` 写明合入范围
6. **推送** — `git push origin main`

## 网络不稳时的备选

若 `git fetch upstream` 失败，可下载：

```text
https://github.com/xinkyle/Voconly/compare/DDZH-DEV:main...xinkyle:main.patch
```

然后 `git am --3way`，冲突按上面原则解决；完成后仍更新 `.upstream-revision` 为官方 tip。
