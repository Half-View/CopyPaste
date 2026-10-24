use cp_core::paste::Failure;
use cp_core::tongue::Tongue;

pub fn why_not(failure: Failure, tongue: Tongue) -> &'static str {
    match failure {
        Failure::NotForeground | Failure::ForegroundTimeout => tongue.pick(
            "la ventana no volvió al frente; sigue copiado",
            "the window never came back to the front; still copied",
            "窗口没有回到前面; 仍已复制",
        ),
        Failure::NoKeyboardFocus => tongue.pick(
            "ahí no había dónde escribir; sigue copiado",
            "there was nowhere to type there; still copied",
            "那里没有可输入的地方; 仍已复制",
        ),
        Failure::TargetGone => tongue.pick(
            "esa ventana ya no está; sigue copiado",
            "that window is gone; still copied",
            "那个窗口已经不在了; 仍已复制",
        ),
        Failure::SendDenied => tongue.pick(denied_es(), denied_en(), denied_zh()),
        Failure::InputProtected => tongue.pick(
            "el sistema protege lo que se escribe; sigue copiado",
            "the system is protecting what is typed; still copied",
            "系统正在保护输入内容; 仍已复制",
        ),
        Failure::TargetElevated => tongue.pick(
            "esa ventana corre como administrador; sigue copiado",
            "that window runs as administrator; still copied",
            "那个窗口以管理员身份运行; 仍已复制",
        ),
    }
}

pub fn cannot_open() -> &'static str {
    crate::say::pick(
        "no se pudo abrir: puede que ya no esté ahí",
        "could not open it: it may not be there any more",
        "无法打开：它可能已经不在了",
    )
}

pub fn cannot_open_link() -> &'static str {
    crate::say::pick(
        "no se pudo abrir el enlace",
        "that link could not be opened",
        "无法打开这个链接",
    )
}

pub fn cannot_name() -> &'static str {
    crate::say::pick(
        "no se pudo guardar el nombre",
        "that name could not be kept",
        "无法保存这个名称",
    )
}

pub fn cannot_rewrite() -> &'static str {
    crate::say::pick(
        "no se pudo guardar el texto",
        "that text could not be kept",
        "无法保存这段内容",
    )
}

#[cfg(target_os = "macos")]
const fn denied_es() -> &'static str {
    "falta el permiso de accesibilidad; sigue copiado"
}

#[cfg(target_os = "macos")]
const fn denied_en() -> &'static str {
    "the accessibility permission is missing; still copied"
}

#[cfg(target_os = "macos")]
const fn denied_zh() -> &'static str {
    "缺少辅助功能权限; 仍已复制"
}

#[cfg(not(target_os = "macos"))]
const fn denied_es() -> &'static str {
    "el sistema no dejó enviar la pulsación; sigue copiado"
}

#[cfg(not(target_os = "macos"))]
const fn denied_en() -> &'static str {
    "the system refused the keystroke; still copied"
}

#[cfg(not(target_os = "macos"))]
const fn denied_zh() -> &'static str {
    "系统拒绝发送按键; 仍已复制"
}

#[cfg(test)]
#[path = "excuse_test.rs"]
mod tests;
