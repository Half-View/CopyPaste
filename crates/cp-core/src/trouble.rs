#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    Unstarted,
    HistoryReplaced,
    HistoryUnopened,
    Undrawn,
    Unwatched,
    Unemptied,
    ClipboardDenied,
    Stopped,
    Unsteady,
    Unanswering,
}

pub const ALL: [Trouble; 10] = [
    Trouble::Unstarted,
    Trouble::HistoryReplaced,
    Trouble::HistoryUnopened,
    Trouble::Undrawn,
    Trouble::Unwatched,
    Trouble::Unemptied,
    Trouble::ClipboardDenied,
    Trouble::Stopped,
    Trouble::Unsteady,
    Trouble::Unanswering,
];

impl Trouble {
    pub fn still_keeping(self) -> bool {
        matches!(self, Self::HistoryReplaced | Self::Unemptied)
    }

    pub fn key(self) -> &'static str {
        match self {
            Trouble::Unstarted => "unstarted",
            Trouble::HistoryReplaced => "history-replaced",
            Trouble::HistoryUnopened => "history-unopened",
            Trouble::Undrawn => "undrawn",
            Trouble::Unwatched => "unwatched",
            Trouble::Unemptied => "unemptied",
            Trouble::ClipboardDenied => "clipboard-denied",
            Trouble::Stopped => "stopped",
            Trouble::Unsteady => "unsteady",
            Trouble::Unanswering => "unanswering",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        ALL.into_iter().find(|one| one.key() == key.trim())
    }

    pub fn worded(self, tongue: crate::tongue::Tongue) -> &'static str {
        let [es, en, zh] = match self {
            Trouble::Unstarted => [
                "el panel no pudo arrancar",
                "the panel could not start",
                "面板无法启动",
            ],
            Trouble::HistoryReplaced => [
                "el historial estaba dañado y se empezó uno nuevo",
                "the history was damaged and a new one was started",
                "历史已损坏，已重新开始一份",
            ],
            Trouble::HistoryUnopened => [
                "no se pudo abrir el historial",
                "the history could not be opened",
                "无法打开历史",
            ],
            Trouble::Undrawn => [
                "no se pudo dibujar el panel",
                "the panel could not be drawn",
                "无法绘制面板",
            ],
            Trouble::Unwatched => [
                "nada está vigilando el portapapeles",
                "nothing is watching the clipboard",
                "没有在监视剪贴板",
            ],
            Trouble::Unemptied => [
                "no se pudo vaciar el historial",
                "the history could not be emptied",
                "无法清空历史",
            ],
            Trouble::ClipboardDenied => [
                "el sistema no deja que CoPanda lea el portapapeles",
                "the system does not let CoPanda read the clipboard",
                "系统不允许 CoPanda 读取剪贴板",
            ],
            Trouble::Stopped => [
                "el panel dejó de vigilar el portapapeles",
                "the panel stopped watching the clipboard",
                "面板已停止监视剪贴板",
            ],
            Trouble::Unsteady => [
                "el panel no se mantiene abierto; reinicia CoPanda",
                "the panel will not stay up; restart CoPanda",
                "面板无法保持打开；请重启 CoPanda",
            ],
            Trouble::Unanswering => [
                "el panel no responde",
                "the panel is not answering",
                "面板没有响应",
            ],
        };
        tongue.pick(es, en, zh)
    }
}

#[cfg(test)]
#[path = "trouble_test.rs"]
mod tests;
