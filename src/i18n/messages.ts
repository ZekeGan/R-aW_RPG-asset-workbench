// Source-language keys remain stable; placeholders never translate user-supplied names or paths.
import simplifiedCharacters from './simplified-characters.json'
const chars = new Map(Object.entries(simplifiedCharacters))
// Simplified Chinese is derived from the source text: regional vocabulary first, in this order, then
// single characters. Each line is `source|simplified`; the README and guide quote these labels.
const vocabulary = String.raw`
// Whole phrases first: a word inside them would otherwise be replaced on its own.
檢視並套用|查看并应用
檢視面板|详情面板
展開收合|展开或折叠
未儲存變更|未保存的更改
儲存變更|保存更改
尚未保存的暫存輸入|尚未保存的临时输入
儲存檢查|存储检查
儲存故障|存储故障
無法復原|无法恢复
新增素材至群組|添加素材到分组
檔案非一般檔案|不是普通文件
不是一般檔案|不是普通文件
同名檔案|同名文件
同名檔|同名文件
保留原檔|保留原文件
不可連結到|不能关联到
重新連結|重新关联
偵測外部變更|检测到外部变更
適合畫面|适合窗口
按一下切換|点击切换
或按「|或点击「
配對遭拒|配对被拒绝
操作遭拒|操作被拒绝
// Words.
資料夾|文件夹
資料|数据
副檔名|扩展名
檔案|文件
檔名|文件名
自訂|自定义
專案|项目
匯入|导入
匯出|导出
套用|应用
程式|程序
滑鼠|鼠标
滑桿|滑块
重新整理|刷新
重新命名|重命名
記憶體|内存
資訊|信息
訊息|消息
搜尋|搜索
設定|设置
預設|默认
儲存|保存
復原|撤销
視窗|窗口
群組|分组
建立|创建
開啟|打开
放開|松开
載入|加载
辨識|识别
紀錄|记录
清單|列表
收合|折叠
選取|选择
捨棄|放弃
比對|对比
拖曳|拖动
透過|通过
支援|支持
金鑰|密钥
標頭|文件头
區塊|数据块
損毀|损坏
現況|现状
目前|当前
等候|等待
接合點|联接点
連結|链接
「|“
」|”
`
  .trim()
  .split('\n')
  .filter((line) => !line.startsWith('//'))
  .map((line) => line.split('|') as [string, string])
export function simplify(text: string) {
  const words = vocabulary.reduce((s, [from, to]) => s.replaceAll(from, to), text)
  return [...words].map((c) => chars.get(c) ?? c).join('')
}
const rows = String.raw`
選擇圖片資料夾|Choose image folder|画像フォルダーを選択
操作|Actions|操作
配對|Match|照合
圖片規格一致|Image specifications match|画像の仕様が一致
返回工作臺|Back to workbench|ワークベンチに戻る
放大匯入圖片|Enlarge incoming image|インポート画像を拡大
操作完成|Completed|完了
已恢復至操作前|Recovered to previous state|操作前の状態に復旧済み
寫入前取消|Cancelled before writing|書き込み前にキャンセル
準備曾中斷|Preparation interrupted|準備が中断されました
備份完成，操作未結束|Backup saved; operation unfinished|バックアップ済み、操作未完了
寫入曾中斷|Writing interrupted|書き込みが中断されました
恢復曾中斷|Recovery interrupted|復旧が中断されました
恢復未完成|Recovery incomplete|復旧未完了
檢查備份、外部變更與檔案完整性…|Checking backups, external changes and file integrity…|バックアップ、外部変更、ファイル整合性を確認中…
套用到遊戲|Apply to game|ゲームに適用
還原遊戲圖片|Restore game images|ゲーム画像を元に戻す
遊戲位置|Game location|ゲームの場所
套用|Apply|適用
還原|Restore|復元
選取|Select|選択
原圖|Original|元画像
待套用|Pending|適用待ち
處理中，請勿關閉|Processing; do not close|処理中です。閉じないでください
搜尋素材|Search assets|素材を検索
搜尋檔名或路徑|Search filename or path|ファイル名またはパスを検索
原始資料夾|Original folders|元のフォルダー
全部原始資料夾|All original folders|すべての元フォルダー
已加入群組|Already in group|グループに追加済み
沒有符合條件的素材|No matching assets|一致する素材はありません
取消|Cancel|キャンセル
加入素材|Add assets|素材を追加
選擇封面|Select cover|カバーを選択
專案設定|Project settings|プロジェクト設定
專案名稱|Project name|プロジェクト名
專案封面|Project cover|プロジェクトのカバー
專案封面預覽|Project cover preview|カバープレビュー
儲存後使用預設素材封面|The default cover will be used after saving|保存後、既定の素材カバーを使用します
尚無封面|No cover|カバーなし
從專案素材選擇|Choose from project|プロジェクト素材から選択
匯入封面圖片|Import cover image|カバー画像をインポート
恢復預設封面|Reset cover|カバーをリセット
遊戲位置已重新連結並保存|Game location relinked and saved|ゲームの場所を再リンクして保存しました
重新連結遊戲位置|Relink game location|ゲームの場所を再リンク
儲存變更|Save changes|変更を保存
選擇專案封面|Choose project cover|プロジェクトのカバーを選択
永久刪除專案「{0}」？|Permanently delete project “{0}”?|プロジェクト「{0}」を完全に削除しますか？
遊戲位置：|Game location:|ゲームの場所：
將刪除此工具保存的原圖備份、替換版本、封面、群組與操作歷史，且無法復原。|This permanently deletes the tool's original backups, replacement versions, cover, groups and operation history. This cannot be undone.|このツールが保存した元画像のバックアップ、置換バージョン、カバー、グループ、操作履歴を完全に削除します。元に戻せません。
遊戲資料夾不會被刪除，已套用的圖片將維持現狀。刪除後，無法再透過本專案還原原圖。尚未套用的變更將一併刪除。|The game folder is not deleted. Applied images remain unchanged. You will lose this project's ability to restore originals. Pending changes are also deleted.|ゲームフォルダーは削除しません。適用済み画像は現状を保持します。このプロジェクトから元画像に戻せなくなり、未適用の変更も削除されます。
我了解將失去原圖備份與還原能力|I understand that original backups and restore capability will be lost|元画像のバックアップと復元機能を失うことを理解しました
此專案有未完成恢復；我確認放棄恢復，遊戲可能處於部分套用狀態|Recovery is incomplete. I agree to abandon it; the game may be only partially modified|復旧が未完了です。ゲームが一部のみ適用された状態のまま、復旧を放棄することを確認します
清理未完成，可重試：{0}|Cleanup incomplete; retry available: {0}|削除処理は未完了です。再試行できます：{0}
清理中…|Cleaning up…|削除処理中…
永久刪除|Delete permanently|完全に削除
全部素材|All assets|すべての素材
本資料夾|This folder|このフォルダー
只看這個資料夾|Show only this folder|このフォルダーだけを表示
全部收合|Collapse all|すべて折りたたむ
全部展開|Expand all|すべて展開
展開收合 {0}|Expand/collapse {0}|{0} を展開／折りたたむ
自訂群組|Custom groups|カスタムグループ
處理中…|Processing…|処理中…
無法預覽|Preview unavailable|プレビュー不可
放大圖片|Enlarge image|画像を拡大
關閉彈窗|Close dialog|ダイアログを閉じる
適合畫面|Fit to window|ウィンドウに合わせる
· 拖曳／滾輪縮放|· Drag to pan / scroll to zoom|· ドラッグで移動／ホイールで拡大縮小
上傳替換圖片|Upload replacement|置換画像をアップロード
待匯入圖片|Image to import|インポート予定の画像
圖片規格與原圖不同|Image specifications differ from the original|元画像と仕様が異なります
我接受以上差異|I accept these differences|上記の差異を承認します
確認匯入|Confirm import|インポートを確定
匯出 {0}；略過 {1}；失敗 {2} {3}|Exported {0}; skipped {1}; failed {2} {3}|エクスポート {0}、スキップ {1}、失敗 {2} {3}
匯出原圖|Export original|元画像を書き出す
預覽 V{0}|Preview V{0}|V{0} をプレビュー
確認|Confirm|確認
清理未完成，請重試刪除|Cleanup incomplete; retry deletion|削除処理が未完了です。再試行してください
掃描完成|Scan complete|スキャン完了
有注意事項|Needs attention|要確認
掃描已取消|Scan cancelled|スキャンをキャンセル済み
掃描曾中斷|Scan interrupted|スキャン中断
掃描失敗|Scan failed|スキャン失敗
掃描中|Scanning|スキャン中
載入專案…|Loading projects…|プロジェクトを読み込み中…
無法檢查遊戲位置|Cannot check game location|ゲームの場所を確認できません
發現未完成操作，請確認恢復|Unfinished operation found; confirm recovery|未完了の操作があります。復旧を確認してください
· 原始基準已保存|· Original baseline saved|· 元画像の基準を保存済み
已取消選擇資料夾|Folder selection cancelled|フォルダー選択をキャンセルしました
請選擇群組|Select a group|グループを選択してください
群組變更已保存|Group changes saved|グループの変更を保存しました
重新掃描新增素材|Scan for new assets|追加素材をスキャン
儲存失敗，修改已鎖定|Save failed; changes are locked|保存に失敗しました。変更はロックされています
儲存檢查已通過|Storage check passed|保存先の検証に成功しました
重試儲存檢查|Retry storage check|保存先の検証を再試行
建立新遊戲專案|Create game project|ゲームプロジェクトを作成
留空則使用遊戲名稱|Leave blank to use game name|空欄の場合はゲーム名を使用
遊戲資料夾|Game folder|ゲームフォルダー
尚未選擇遊戲資料夾|No game folder selected|ゲームフォルダーが未選択
選擇資料夾|Choose folder|フォルダーを選択
已辨識 RPG Maker|Detected RPG Maker|検出した RPG Maker
標準加密圖片|Standard encrypted images|標準暗号化画像
未加密圖片|Unencrypted images|暗号化なしの画像
建立專案|Create project|プロジェクトを作成
掃描中…|Scanning…|スキャン中…
取消掃描|Cancel scan|スキャンをキャンセル
遊戲專案|Game projects|ゲームプロジェクト
開啟專案|Open project|プロジェクトを開く
重試刪除|Retry deletion|削除を再試行
刪除專案|Delete project|プロジェクトを削除
正在檢查遊戲位置…|Checking game location…|ゲームの場所を確認中…
新增素材|Add assets|素材を追加
搜尋檔名|Search filenames|ファイル名を検索
狀態篩選|Filter by status|状態で絞り込み
預覽背景|Preview background|プレビュー背景
棋盤格|Checkerboard|市松模様
白色|White|白
黑色|Black|黒
自訂|Custom|カスタム
自訂背景色|Custom background color|背景色を指定
全選目前篩選結果|Select all filtered assets|絞り込み結果をすべて選択
加入群組|Add to group|グループに追加
從目前群組移除|Remove from group|グループから除外
匯出|Export|エクスポート
目前範圍沒有素材|No assets in this scope|この範囲に素材はありません
確認掃描差異|Review scan changes|スキャンの差分を確認
掃描結果已保存|Scan results saved|スキャン結果を保存しました
確認新增|Confirm additions|追加を確定
匯出圖片|Export images|画像をエクスポート
範圍|Scope|範囲
目前篩選範圍|Current filter|現在の絞り込み範囲
整個專案|Entire project|プロジェクト全体
來源|Source|元データ
選擇目的地並匯出|Choose destination and export|保存先を選択してエクスポート
建立群組|Create group|グループ作成
刪除群組|Delete group|グループを削除
群組名稱|Group name|グループ名
重新命名群組|Rename group|グループ名を変更
目標群組|Target group|対象グループ
專案及工具保存的相關資料已刪除；遊戲維持現狀|Project and saved tool data deleted; game unchanged|プロジェクトと関連する保存データを削除しました。ゲームは変更していません
新增素材至群組「{0}」|Add assets to “{0}”|グループ「{0}」に素材を追加
素材已加入群組|Assets added to group|素材をグループに追加しました
確認大圖處理|Confirm large image processing|大きな画像の処理を確認
{0}\n{1} × {2}\n大圖處理可能使用較多記憶體與時間，將逐張處理並保留原檔。是否繼續？|{0}\n{1} × {2}\nLarge images may require more memory and time. Images are processed one at a time and originals are preserved. Continue?|{0}\n{1} × {2}\n大きな画像はメモリと時間を多く使用する場合があります。1枚ずつ処理し、元ファイルは保持します。続行しますか？
繼續處理大圖|Process large image|大きな画像を処理
已取消大圖處理|Large image processing cancelled|大きな画像の処理をキャンセルしました
語言|Language|言語
目前沒有待套用素材。|No pending assets.|適用待ちの素材はありません。
操作紀錄（{0}）|Operation history ({0})|操作履歴（{0}）
已選 {0} 張|{0} selected|{0} 枚選択済み
遊戲位置無法驗證，套用／還原已停用。|The game location cannot be verified. Apply and restore are disabled.|ゲームの場所を確認できません。適用と復元は無効です。
發現未完成操作。恢復後回到該次操作開始前的版本。|An unfinished operation was found. Recovering returns to the versions before it started.|未完了の操作があります。復旧すると、その操作の開始前のバージョンに戻ります。
恢復到操作前|Recover to before the operation|操作前に復旧
全選|Select all|すべて選択
已選 {0} / {1} 張|{0} / {1} selected|{0} / {1} 枚選択
目前沒有寫進遊戲的替換圖。|No replacements are in the game.|ゲームに書き込まれた差し替え画像はありません。
{0} 張|{0}|{0} 枚
多個候選，請選擇|Several candidates; choose one|候補が複数あります。選択してください
找不到對應素材|No matching asset|対応する素材がありません
同一素材被配對多次|Same asset paired more than once|同じ素材に複数回ペアリングされています
檢查中…|Checking…|確認中…
規格不同，需要接受|Different format; needs accepting|仕様が異なります。承認が必要です
批量匯入|Batch import|一括インポート
配對範圍|Match within|ペアリング範囲
全部資料夾|All folders|すべてのフォルダー
拖曳多張圖片到此處，或選擇圖片資料夾|Drop several images here, or choose an image folder|ここに複数の画像をドロップするか、画像フォルダーを選択
需要處理|Needs attention|要対応
已就緒|Ready|準備完了
全部|All|すべて
全部接受差異（{0}）|Accept all differences ({0})|すべての差異を承認（{0}）
已接受差異|Differences accepted|差異を承認済み
接受|Accept|承認
沒有需要處理的圖片。|Nothing needs attention.|対応が必要な画像はありません。
沒有圖片。|No images.|画像はありません。
已匯入 {0} 張；尚未匯入的在下方繼續處理|Imported {0}; finish the rest below|{0} 枚をインポートしました。残りは下で続けてください
已匯入 {0} 張|Imported {0}|{0} 枚をインポートしました
匯入 {0} 張|Import {0}|{0} 枚をインポート
接受全部差異？|Accept all differences?|すべての差異を承認しますか？
接受 {0} 張|Accept {0}|{0} 枚を承認
選擇素材…|Choose an asset…|素材を選択…
輸入檔名搜尋…|Type a file name…|ファイル名で検索…
建議|Suggested|候補
不匯入這張|Do not import this one|この画像はインポートしない
{0} 已換成 {1}|{0} now uses {1}|{0} を {1} に切り替えました
{0} 已匯入 {1}|{0}: imported {1}|{0}：{1} をインポートしました
原圖 · 遊戲中|Original · in game|元画像 · ゲーム内
遊戲中 {0}|In game {0}|ゲーム内 {0}
選用 {0} · 待套用|Selected {0} · pending|選択 {0} · 適用待ち
這裡只接受一張圖片；多張請拖到素材清單做批量匯入。|Only one image here; drop several on the asset list for a batch import.|ここには1枚だけドロップできます。複数の場合は素材一覧にドロップして一括インポートしてください。
收合檢視面板|Collapse the inspector|詳細パネルを閉じる
比對方式|Compare mode|比較方法
並排|Side by side|並べる
滑桿|Slider|スライダー
切換|Flip|切り替え
選用與遊戲中相同，沒有可比對的變更。|The selection is what the game has; nothing to compare.|選択中の画像はゲーム内と同じです。比較する変更はありません。
遊戲中|In game|ゲーム内
選用|Selected|選択中
比對位置|Compare position|比較位置
目前顯示：選用（按一下切換）|Showing: selected (click to flip)|表示中：選択中（クリックで切り替え）
目前顯示：遊戲中（按一下切換）|Showing: in game (click to flip)|表示中：ゲーム内（クリックで切り替え）
接受差異並匯入|Accept differences and import|差異を承認してインポート
捨棄|Discard|破棄
還原這張為原圖|Restore this one to the original|この画像を元画像に復元
版本|Versions|バージョン
換成這版|Use this version|このバージョンに切り替え
刪除 V{0}|Delete V{0}|V{0} を削除
刪除|Delete|削除
預覽原圖|Preview original|元画像をプレビュー
換回原圖|Use the original|元画像に戻す
匯出選用版本|Export selected version|選択中のバージョンをエクスポート
永久刪除此版本？|Delete this version permanently?|このバージョンを完全に削除しますか？
圖片與上傳紀錄會被刪除，且無法復原。|The image and its upload record are deleted and cannot be recovered.|画像とアップロード履歴が削除され、元に戻せません。
{0} 張待套用|{0} pending|{0} 枚が適用待ち
最小化|Minimize|最小化
還原視窗|Restore window|元のサイズに戻す
最大化|Maximize|最大化
關閉|Close|閉じる
復原|Undo|元に戻す
關閉提示|Dismiss|閉じる
· 遊戲中| · in game| · ゲーム内
已從「{0}」移除 {1} 張|Removed {1} from "{0}"|「{0}」から {1} 枚を外しました
請將單張圖片拖到目標素材的替換格|Drop a single image on the target asset's replacement slot|1枚の画像は対象素材の差し替え枠にドロップしてください
搜尋檔名（Ctrl+F）|Search file names (Ctrl+F)|ファイル名を検索（Ctrl+F）
匯出圖片…|Export images…|画像をエクスポート…
還原遊戲…|Restore game…|ゲームを復元…
遊戲辨識完成|Game detected|ゲームを認識しました
尚無遊戲專案。|No game projects yet.|ゲームプロジェクトはまだありません。
取消選取|Clear selection|選択を解除
檢視面板|Inspector|詳細パネル
規格不同|different format|仕様が異なる
把圖片拖到這裡替換|Drop an image here to replace|ここに画像をドロップして差し替え
拖入替換圖|Drop replacement|差し替え画像をドロップ
無法讀取|Unreadable|読み込めません
{0} 待套用|{0} pending|{0} 適用待ち
調整檢視面板寬度|Resize the inspector|詳細パネルの幅を調整
{0} 張待套用、{1} 張遊戲中|{0} pending, {1} in the game|適用待ち {0} 枚、ゲーム内 {1} 枚
回到專案首頁|Back to projects|プロジェクト一覧に戻る
回到專案首頁 · RPG Asset Workbench {0}|Back to projects · RPG Asset Workbench {0}|プロジェクト一覧に戻る · RPG Asset Workbench {0}
縮小|Zoom out|縮小
放大|Zoom in|拡大
調整資料夾欄寬度|Resize the folder list|フォルダー一覧の幅を調整
拖動調整寬度，雙擊恢復預設|Drag to resize, double-click to reset|ドラッグで幅を調整、ダブルクリックで元に戻す
放開以建立專案|Drop to create a project|ドロップしてプロジェクトを作成
放開以開啟專案|Drop to open the project|ドロップしてプロジェクトを開く
這不是 RPG Maker 遊戲資料夾|This is not an RPG Maker game folder|RPG Maker のゲームフォルダーではありません
請拖入含有 Game.exe 或 index.html 的遊戲資料夾|Drop the game folder that contains Game.exe or index.html|Game.exe または index.html があるゲームフォルダーをドロップしてください
圖片要先開啟專案|Open a project before dropping images|画像はプロジェクトを開いてから
開啟專案後，再拖到素材上|Open the project, then drop images on its assets|プロジェクトを開き、素材の上にドロップしてください
一次只能拖入一個遊戲|Drop one game at a time|一度にドロップできるゲームは 1 つです
無法讀取這個位置|Cannot read this location|この場所を読み取れません
目前無法建立專案|Cannot create a project right now|現在プロジェクトを作成できません
請等目前的操作完成|Wait for the current operation to finish|現在の操作が終わるまでお待ちください
正在辨識…|Detecting…|検出中…
掃描進度|Scan progress|スキャンの進行状況
{0} / {1} 張|{0} / {1} images|{0} / {1} 枚
正在列出圖片…|Listing images…|画像を一覧中…
注意 {0} 張|{0} need attention|要確認 {0} 枚
這個遊戲在最近刪除裡|This game is in Recently deleted|このゲームは「最近削除した項目」にあります
請先在首頁還原「{0}」或永久刪除|Restore “{0}” on the project list or delete it permanently first|プロジェクト一覧で「{0}」を復元するか、完全に削除してください
已將「{0}」移到最近刪除|Moved “{0}” to Recently deleted|「{0}」を最近削除した項目に移動しました
最近刪除（{0}）|Recently deleted ({0})|最近削除した項目（{0}）
全部永久刪除|Delete all permanently|すべて完全に削除
永久刪除最近刪除裡的 {0} 個專案？|Permanently delete the {0} projects in Recently deleted?|最近削除した項目の {0} 件のプロジェクトを完全に削除しますか？
遊戲資料夾不會被刪除，已套用的圖片將維持現狀。刪除後，無法再透過這些專案還原原圖。尚未套用的變更將一併刪除。|The game folders are not deleted. Applied images remain unchanged. You will lose these projects' ability to restore originals. Pending changes are also deleted.|ゲームフォルダーは削除しません。適用済み画像は現状を保持します。これらのプロジェクトから元画像に戻せなくなり、未適用の変更も削除されます。
{0} 有未完成恢復；我確認放棄恢復，遊戲可能處於部分套用狀態|Recovery is incomplete for {0}. I agree to abandon it; the games may be only partially modified|{0} の復旧が未完了です。ゲームが一部のみ適用された状態のまま、復旧を放棄することを確認します
保留 30 天，之後自動永久刪除。遊戲不受影響。|Kept for 30 days, then deleted permanently. Games are not affected.|30 日間保持され、その後完全に削除されます。ゲームには影響しません。
{0} 刪除 · 剩 {1} 天 · {2}|Deleted {0} · {1} days left · {2}|{0} に削除 · 残り {1} 日 · {2}
把遊戲資料夾拖到這裡，或按「建立專案」|Drop a game folder here, or press “Create project”|ゲームフォルダーをここにドロップするか、「プロジェクトを作成」を押してください
重新連結|Relink|再リンク
第一次掃描沒有完成，請刪除專案後重新建立|The first scan did not finish. Delete the project and create it again.|最初のスキャンが完了していません。プロジェクトを削除して作り直してください。
刪除專案…|Delete project…|プロジェクトを削除…
有未完成的操作|Unfinished operation|未完了の操作があります
沒有待套用|Nothing pending|適用待ちはありません
處理未完成操作|Resolve unfinished operation|未完了の操作を処理
檢視並套用|Review and apply|確認して適用
新增（會保存）|New (will be saved)|新規（保存されます）
既有變更（不覆寫基準）|Changed (baseline kept)|変更あり（基準は上書きしません）
來源缺失（保留工具資料）|Missing (tool data kept)|元ファイルなし（ツールのデータは保持）
勾選的素材（{0}）|Checked assets ({0})|チェックした素材（{0}）
選用版本（無選用則原圖）|Selected version (original if none)|選択中のバージョン（なければ元画像）
套用 {0} 張|Apply {0}|{0} 枚を適用
還原 {0} 張|Restore {0}|{0} 枚を復元
已套用 {0} 張到遊戲|Applied {0} to the game|{0} 枚をゲームに適用しました
已還原 {0} 張為原圖|Restored {0} to the original|{0} 枚を元画像に復元しました
`
export const messages: Record<string, [string, string]> = Object.fromEntries(
  rows
    .trim()
    .split('\n')
    .map((line) => {
      const [key, en, ja] = line.split('|').map((s) => s.replaceAll('\\n', '\n'))
      return [key, [en, ja]]
    }),
)
