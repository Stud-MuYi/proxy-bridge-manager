use std::env;

#[derive(Clone, Copy, PartialEq)]
pub enum Lang {
    En,
    ZhCn,
}

#[derive(Clone, Copy)]
pub struct Strings {
    pub lang: Lang,
}

impl Strings {
    pub fn detect() -> Self {
        let lang = detect_lang();
        Strings { lang }
    }

    pub fn app_title(&self) -> &'static str {
        match self.lang {
            Lang::ZhCn => "代理桥接管理器",
            Lang::En => "Proxy Bridge Manager",
        }
    }

    pub fn header(&self) -> &'static str {
        match self.lang {
            Lang::ZhCn => "代理桥接管理器",
            Lang::En => "Proxy Bridge Manager",
        }
    }

    pub fn host_label(&self) -> &'static str {
        match self.lang {
            Lang::ZhCn => "主机地址：",
            Lang::En => "Host:",
        }
    }

    pub fn port_label(&self) -> &'static str {
        match self.lang {
            Lang::ZhCn => "端口：",
            Lang::En => "Port:",
        }
    }

    pub fn type_label(&self) -> &'static str {
        match self.lang {
            Lang::ZhCn => "类型：",
            Lang::En => "Type:",
        }
    }

    pub fn btn_enable_all(&self) -> &'static str {
        match self.lang {
            Lang::ZhCn => "全部开启",
            Lang::En => "Enable All",
        }
    }

    pub fn btn_disable_all(&self) -> &'static str {
        match self.lang {
            Lang::ZhCn => "全部关闭",
            Lang::En => "Disable All",
        }
    }

    pub fn comp_terminal(&self) -> &'static str {
        match self.lang {
            Lang::ZhCn => "终端（curl/wget 等）",
            Lang::En => "Terminal (curl/wget etc.)",
        }
    }

    pub fn comp_gnome(&self) -> &'static str {
        match self.lang {
            Lang::ZhCn => "GNOME 桌面（Firefox 等）",
            Lang::En => "GNOME Desktop (Firefox etc.)",
        }
    }

    pub fn comp_apt(&self) -> &'static str {
        "apt"
    }

    pub fn comp_snap(&self) -> &'static str {
        "snap"
    }

    pub fn comp_git(&self) -> &'static str {
        "git"
    }

    pub fn status_fmt(&self, count: usize) -> String {
        match self.lang {
            Lang::ZhCn => format!("已为 {} 个组件启用代理", count),
            Lang::En => format!("Proxy enabled for {} component(s)", count),
        }
    }

    pub fn err_enable_fmt(&self, comp: &str, detail: &str) -> String {
        match self.lang {
            Lang::ZhCn => format!("开启 {} 代理失败：\n{}\n\n是否重试？", comp, detail),
            Lang::En => format!("Failed to enable proxy for {}:\n{}\n\nRetry?", comp, detail),
        }
    }

    pub fn err_disable_fmt(&self, comp: &str, detail: &str) -> String {
        match self.lang {
            Lang::ZhCn => format!("关闭 {} 代理失败：\n{}\n\n是否重试？", comp, detail),
            Lang::En => format!("Failed to disable proxy for {}:\n{}\n\nRetry?", comp, detail),
        }
    }

    pub fn btn_cancel(&self) -> &'static str {
        match self.lang {
            Lang::ZhCn => "取消",
            Lang::En => "Cancel",
        }
    }

    pub fn btn_retry(&self) -> &'static str {
        match self.lang {
            Lang::ZhCn => "重试",
            Lang::En => "Retry",
        }
    }

    pub fn err_init_gtk(&self) -> &'static str {
        match self.lang {
            Lang::ZhCn => "初始化 GTK 失败",
            Lang::En => "Failed to initialize GTK",
        }
    }

    pub fn batch_comp_label(&self) -> &'static str {
        "apt/snap"
    }
}

fn detect_lang() -> Lang {
    let candidates = [
        "LC_ALL",
        "LC_MESSAGES",
        "LANG",
        "LANGUAGE",
    ];
    for var in &candidates {
        if let Ok(val) = env::var(var) {
            let lower = val.to_lowercase();
            if lower.starts_with("zh") {
                return Lang::ZhCn;
            }
            if lower.starts_with("en") {
                return Lang::En;
            }
        }
    }
    Lang::En
}
