//! Built-in beginner tutorial for Fograin Launcher.
//!
//! The launcher keeps the tutorial content in Rust so every client (desktop,
//! Android and future shells) shows the same steps, while the UI only renders
//! the returned guide. Completion is stored under the launcher data root as a
//! small marker file, so it follows a user's data directory and survives
//! upgrades.

use std::path::Path;

use serde::Serialize;

use crate::{LanguagePreference, Result};

/// Marker file written after the user finishes or dismisses the tutorial.
pub const COMPLETION_FILE: &str = "tutorial.completed";

/// One action the UI can offer inside a tutorial step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TutorialAction {
    /// Stable action id; `forum_login` opens the Crystelf Lab login flow.
    pub id: &'static str,
    pub label: String,
}

/// One step of the beginner tutorial.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TutorialStep {
    pub id: &'static str,
    pub title: String,
    pub body: String,
    pub tip: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<TutorialAction>,
}

/// The complete tutorial guide returned to a client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TutorialGuide {
    pub language: &'static str,
    pub title: String,
    pub subtitle: String,
    pub finish_label: String,
    pub completed: bool,
    pub steps: Vec<TutorialStep>,
}

/// Whether the tutorial has already been finished for this data root.
#[must_use]
pub fn completed(root: &Path) -> bool {
    root.join(COMPLETION_FILE).is_file()
}

/// Persists the tutorial completion marker.
pub fn mark_completed(root: &Path) -> Result<()> {
    crate::util::write_atomic(&root.join(COMPLETION_FILE), b"completed\n")
}

/// Builds the localized beginner guide.
///
/// `System` means the caller did not resolve the host locale, so the guide
/// falls back to Simplified Chinese, the project's base language.
#[must_use]
pub fn guide(language: LanguagePreference, completed: bool) -> TutorialGuide {
    let language = match language {
        LanguagePreference::System => LanguagePreference::SimplifiedChinese,
        other => other,
    };
    let (title, subtitle, finish_label, steps) = match language {
        LanguagePreference::TraditionalChinese => traditional_chinese(),
        LanguagePreference::English => english(),
        LanguagePreference::Japanese => japanese(),
        LanguagePreference::SimplifiedChinese | LanguagePreference::System => simplified_chinese(),
    };
    let login_label = match language {
        LanguagePreference::TraditionalChinese => "點此登入",
        LanguagePreference::English => "Sign in here",
        LanguagePreference::Japanese => "ここからログイン",
        LanguagePreference::SimplifiedChinese | LanguagePreference::System => "点此登录",
    };
    TutorialGuide {
        language: language.as_str(),
        title: title.to_string(),
        subtitle: subtitle.to_string(),
        finish_label: finish_label.to_string(),
        completed,
        steps: steps
            .into_iter()
            .map(|(id, title, body, tip)| TutorialStep {
                id,
                title: title.to_string(),
                body: body.to_string(),
                tip: tip.to_string(),
                action: (id == "account").then(|| TutorialAction {
                    id: "forum_login",
                    label: login_label.to_string(),
                }),
            })
            .collect(),
    }
}

type StepText = (&'static str, &'static str, &'static str, &'static str);

fn simplified_chinese() -> (&'static str, &'static str, &'static str, Vec<StepText>) {
    (
        "新手使用教程",
        "六步快速开始你的 Minecraft 之旅",
        "完成教程",
        vec![
            (
                "download",
                "下载并安装游戏",
                "在主页点击“下载游戏”，或打开底部/侧边的“下载”页。选择 Minecraft 版本，按需选择 Fabric、Quilt、Forge、NeoForge 或 OptiFine 加载器，然后开始安装。",
                "安装过程中可以在下载队列查看进度、暂停或取消任务。",
            ),
            (
                "java",
                "准备 Java 运行时",
                "启动器会自动查找系统中的 Java。若缺少游戏所需版本，会自动下载托管运行时；打开“设置 → Java”可以查看、安装或手动指定 Java。",
                "首次安装游戏时保持网络畅通，Java 运行时下载可能需要一些时间。",
            ),
            (
                "account",
                "设置玩家名称并登录账户",
                "点击右上角头像打开账户面板，可以自定义离线名称：3–16 位字母、数字或下划线，并在保存前自动进行敏感词检测。也可以点击下方“点此登录”登录 Crystelf Lab 社区，登录后可将社区 ID 作为离线名称使用。",
                "登录社区后会询问是否用社区 ID 替换当前离线名称；也可以在“设置 → 通用 → 离线名称来源”中选择使用启动器离线账户名称还是社区 ID。",
            ),
            (
                "launch",
                "选择实例并启动游戏",
                "回到主页，在实例列表中选择要玩的实例，点击“开始游戏”。首次启动会补齐缺失文件，之后会直接进入游戏。",
                "可以在实例设置中调整内存、JVM 参数、分辨率与游戏目录。",
            ),
            (
                "content",
                "管理模组与内容",
                "打开“实例”，选择实例后进入内容管理，可以查看和开关模组、资源包、光影、世界与数据包，也可以下载整合包。",
                "模组通常需要与游戏版本和加载器版本匹配，下载前请留意版本信息。",
            ),
            (
                "help",
                "遇到问题时怎么办",
                "在实例的诊断页查看游戏日志和崩溃分析，并导出脱敏诊断包；需要再次查看本教程时，打开主页右上角菜单中的“新手教程”。",
                "导出诊断包前请确认其中不含你不想分享的隐私信息。",
            ),
        ],
    )
}

fn traditional_chinese() -> (&'static str, &'static str, &'static str, Vec<StepText>) {
    (
        "新手使用教程",
        "六步快速開始你的 Minecraft 之旅",
        "完成教程",
        vec![
            (
                "download",
                "下載並安裝遊戲",
                "在主頁點擊「下載遊戲」，或開啟底部/側邊的「下載」頁。選擇 Minecraft 版本，依需要選擇 Fabric、Quilt、Forge、NeoForge 或 OptiFine 載入器，然後開始安裝。",
                "安裝過程中可以在下載佇列查看進度、暫停或取消任務。",
            ),
            (
                "java",
                "準備 Java 執行環境",
                "啟動器會自動尋找系統中的 Java。若缺少遊戲所需版本，會自動下載託管執行環境；開啟「設定 → Java」可以查看、安裝或手動指定 Java。",
                "首次安裝遊戲時請保持網路暢通，Java 執行環境下載可能需要一些時間。",
            ),
            (
                "account",
                "設定玩家名稱並登入帳戶",
                "點擊右上角頭像開啟帳戶面板，可以自訂離線名稱：3–16 位字母、數字或底線，並在儲存前自動進行敏感詞偵測。也可以點擊下方「點此登入」登入 Crystelf Lab 社群，登入後可將社群 ID 作為離線名稱使用。",
                "登入社群後會詢問是否用社群 ID 替換目前的離線名稱；也可以在「設定 → 通用 → 離線名稱來源」中選擇使用啟動器離線帳戶名稱還是社群 ID。",
            ),
            (
                "launch",
                "選擇實例並啟動遊戲",
                "回到主頁，在實例列表中選擇要玩的實例，點擊「開始遊戲」。首次啟動會補齊缺少的檔案，之後會直接進入遊戲。",
                "可以在實例設定中調整記憶體、JVM 參數、解析度與遊戲目錄。",
            ),
            (
                "content",
                "管理模組與內容",
                "開啟「實例」，選擇實例後進入內容管理，可以檢視及開關模組、資源包、光影、世界與資料包，也可以下載整合包。",
                "模組通常需要與遊戲版本和載入器版本相符，下載前請留意版本資訊。",
            ),
            (
                "help",
                "遇到問題時怎麼辦",
                "在實例的診斷頁檢視遊戲日誌和崩潰分析，並匯出脫敏診斷包；需要再次查看本教程時，開啟主頁右上角選單中的「新手教程」。",
                "匯出診斷包前請確認其中不含你不想分享的隱私資訊。",
            ),
        ],
    )
}

fn english() -> (&'static str, &'static str, &'static str, Vec<StepText>) {
    (
        "Getting started",
        "Six quick steps to your first Minecraft session",
        "Finish tutorial",
        vec![
            (
                "download",
                "Download and install a game",
                "On Home, choose “Download game”, or open the Downloads page. Pick a Minecraft version, optionally choose Fabric, Quilt, Forge, NeoForge or OptiFine, and start the install.",
                "You can follow progress, pause or cancel the install from the download queue.",
            ),
            (
                "java",
                "Prepare Java",
                "The launcher finds Java installations on your system automatically. If a required version is missing it downloads a managed runtime; use Settings → Java to inspect, install or pick Java manually.",
                "Keep a network connection available during the first install; runtime downloads can take a while.",
            ),
            (
                "account",
                "Set your player name and sign in",
                "Open the account panel from the avatar in the top-right corner. You can customize the offline name with 3–16 letters, digits or underscores; sensitive words are checked before saving. You can also press “Sign in here” below to sign in to Crystelf Lab and use your community ID as the offline name.",
                "After signing in, the launcher asks whether to replace the current offline name with your community ID. You can also choose the launcher offline name or the community ID under Settings → General → Offline name source.",
            ),
            (
                "launch",
                "Pick an instance and start playing",
                "Go back to Home, select an instance and press “Start game”. The first launch fills in missing files; later launches go straight into the game.",
                "Instance settings adjust memory, JVM arguments, resolution and the game directory.",
            ),
            (
                "content",
                "Manage mods and content",
                "Open Instances, choose an instance and enter its content manager to review and toggle mods, resource packs, shaders, worlds and data packs, or download a modpack.",
                "Mods usually need to match both the game version and the loader version.",
            ),
            (
                "help",
                "Get help when something goes wrong",
                "Use the instance diagnostics page to inspect game logs and crash analysis and export a redacted diagnostic bundle. Reopen this guide from the “Getting started” item in the Home overflow menu.",
                "Check a diagnostic bundle before sharing it so you do not include private information.",
            ),
        ],
    )
}

fn japanese() -> (&'static str, &'static str, &'static str, Vec<StepText>) {
    // Kept as a separate function to make the four locale blocks easy to
    // review side by side.
    (
        "初心者ガイド",
        "6 ステップで Minecraft を始めよう",
        "ガイドを完了",
        vec![
            (
                "download",
                "ゲームをダウンロードしてインストール",
                "ホームの「ゲームをダウンロード」を押すか、「ダウンロード」ページを開きます。Minecraft のバージョンを選び、必要に応じて Fabric、Quilt、Forge、NeoForge、OptiFine を選択してインストールを開始してください。",
                "インストールの進行状況はダウンロードキューで確認でき、一時停止やキャンセルも可能です。",
            ),
            (
                "java",
                "Java ランタイムを準備",
                "ランチャーはシステムの Java を自動的に検出します。必要なバージョンがない場合は管理されたランタイムをダウンロードします。「設定 → Java」から確認、インストール、手動指定ができます。",
                "初回インストール中はネットワークに接続したままにしてください。ランタイムのダウンロードには時間がかかることがあります。",
            ),
            (
                "account",
                "プレイヤー名を設定してログイン",
                "右上のアバターからアカウントパネルを開き、オフライン名を自由に設定できます。名前は 3〜16 文字の英数字またはアンダースコアで、保存前に敏感語チェックが行われます。下の「ここからログイン」から Crystelf Lab にログインし、コミュニティ ID をオフライン名として使うこともできます。",
                "ログイン後、現在のオフライン名をコミュニティ ID に置き換えるか確認されます。「設定 → 一般 → オフライン名の取得元」で、ランチャーのオフライン名とコミュニティ ID を切り替えられます。",
            ),
            (
                "launch",
                "インスタンスを選んでゲームを開始",
                "ホームに戻り、インスタンス一覧から遊びたいものを選んで「ゲーム開始」を押します。初回起動では不足ファイルが補完され、2 回目以降はそのままゲームが始まります。",
                "インスタンス設定ではメモリ、JVM 引数、解像度、ゲームディレクトリを調整できます。",
            ),
            (
                "content",
                "MOD とコンテンツを管理",
                "「インスタンス」を開き、インスタンスを選択してコンテンツ管理へ進むと、MOD、リソースパック、シェーダー、ワールド、データパックの確認とオン/オフ、MOD パックのダウンロードができます。",
                "MOD は通常、ゲームバージョンとローダーバージョンの両方に一致する必要があります。",
            ),
            (
                "help",
                "問題が起きたときは",
                "インスタンスの診断ページでゲームログとクラッシュ分析を確認し、個人情報を取り除いた診断パッケージを書き出せます。このガイドはホーム右上のメニューの「初心者ガイド」から再表示できます。",
                "診断パッケージを共有する前に、公開したくない情報が含まれていないか確認してください。",
            ),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_the_same_six_steps() {
        let languages = [
            LanguagePreference::SimplifiedChinese,
            LanguagePreference::TraditionalChinese,
            LanguagePreference::English,
            LanguagePreference::Japanese,
        ];
        let first: Vec<_> = guide(LanguagePreference::SimplifiedChinese, false)
            .steps
            .iter()
            .map(|step| step.id)
            .collect();
        assert_eq!(first.len(), 6);
        for language in languages {
            let guide = guide(language, false);
            assert_eq!(guide.language, language.as_str());
            assert!(!guide.title.is_empty());
            assert!(!guide.finish_label.is_empty());
            let ids: Vec<_> = guide.steps.iter().map(|step| step.id).collect();
            assert_eq!(ids, first);
            assert!(guide.steps.iter().all(|step| !step.title.is_empty()));
            assert!(guide.steps.iter().all(|step| !step.body.is_empty()));
            assert!(guide.steps.iter().all(|step| !step.tip.is_empty()));
            let account = guide
                .steps
                .iter()
                .find(|step| step.id == "account")
                .expect("account step");
            let action = account.action.as_ref().expect("login action");
            assert_eq!(action.id, "forum_login");
            assert!(!action.label.is_empty());
        }
    }

    #[test]
    fn system_language_falls_back_to_simplified_chinese() {
        let guide = guide(LanguagePreference::System, false);
        assert_eq!(guide.language, "zh-Hans");
    }

    #[test]
    fn completion_marker_round_trips() {
        let directory = tempfile::tempdir().expect("tempdir");
        assert!(!completed(directory.path()));
        mark_completed(directory.path()).expect("mark");
        assert!(completed(directory.path()));
    }
}
