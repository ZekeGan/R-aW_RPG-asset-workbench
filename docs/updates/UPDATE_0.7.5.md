# 0.7.5 更新紀錄

日期：2026-12-11

介面改版批次 D 的後端部分（見 [介面設計](../architecture/DESIGN.md)）。介面尚未改動。

## 變更

- `raw-core` 的套用（`OperationKind::Apply`）可以只套用選取的素材。選取清單是空的時候，行為和以前相同：套用全部待套用。選取的素材如果沒有待套用變更，會在寫入任何檔案前拒絕，訊息是「選取的素材沒有待套用變更」（四語翻譯已補）。
- 外部變更阻擋、備份、原子替換、寫後驗證與恢復流程都沒有改動。

## 驗證

- `cargo test -p raw-core operations`：8 項通過，包含新增的 `applies_only_the_selected_pending_assets`。
- `cargo clippy --workspace --all-targets`：無警告。
- `npm test`：3 個檔案、9 項通過。
