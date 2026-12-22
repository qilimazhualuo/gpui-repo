//! 组件目录：对齐 antd 官网「组件总览」的分类与完整组件列表。

/// 单个组件条目。
#[derive(Clone, Copy)]
pub struct ComponentEntry {
    /// 路由 key（与 antd 官方组件路径一致，如 `float-button`）。
    pub key: &'static str,
    /// 英文组件名。
    pub name: &'static str,
    /// 中文组件名。
    pub zh: &'static str,
    /// 是否已有 demo 页面。
    pub implemented: bool,
}

impl ComponentEntry {
    /// 侧边栏 / 页面标题使用的「英文名 中文名」。
    pub fn label(&self) -> String {
        format!("{} {}", self.name, self.zh)
    }
}

/// 组件分类。
#[derive(Clone, Copy)]
pub struct ComponentCategory {
    pub title: &'static str,
    pub items: &'static [ComponentEntry],
}

macro_rules! entry {
    ($key:literal, $name:literal, $zh:literal) => {
        ComponentEntry {
            key: $key,
            name: $name,
            zh: $zh,
            implemented: false,
        }
    };
    ($key:literal, $name:literal, $zh:literal, done) => {
        ComponentEntry {
            key: $key,
            name: $name,
            zh: $zh,
            implemented: true,
        }
    };
}

/// 与 antd 官网组件总览一致的全部分类与组件。
pub const CATEGORIES: &[ComponentCategory] = &[
    ComponentCategory {
        title: "通用",
        items: &[
            entry!("button", "Button", "按钮", done),
            entry!("float-button", "FloatButton", "悬浮按钮", done),
            entry!("icon", "Icon", "图标", done),
            entry!("typography", "Typography", "排版", done),
        ],
    },
    ComponentCategory {
        title: "布局",
        items: &[
            entry!("divider", "Divider", "分割线", done),
            entry!("flex", "Flex", "弹性布局", done),
            entry!("grid", "Grid", "栅格", done),
            entry!("layout", "Layout", "布局", done),
            entry!("masonry", "Masonry", "瀑布流", done),
            entry!("space", "Space", "间距", done),
            entry!("splitter", "Splitter", "分隔面板", done),
        ],
    },
    ComponentCategory {
        title: "导航",
        items: &[
            entry!("anchor", "Anchor", "锚点", done),
            entry!("breadcrumb", "Breadcrumb", "面包屑", done),
            entry!("dropdown", "Dropdown", "下拉菜单", done),
            entry!("menu", "Menu", "导航菜单", done),
            entry!("pagination", "Pagination", "分页", done),
            entry!("steps", "Steps", "步骤条"),
            entry!("tabs", "Tabs", "标签页"),
        ],
    },
    ComponentCategory {
        title: "数据录入",
        items: &[
            entry!("auto-complete", "AutoComplete", "自动完成"),
            entry!("cascader", "Cascader", "级联选择"),
            entry!("checkbox", "Checkbox", "多选框"),
            entry!("color-picker", "ColorPicker", "颜色选择器"),
            entry!("date-picker", "DatePicker", "日期选择框"),
            entry!("form", "Form", "表单"),
            entry!("input", "Input", "输入框"),
            entry!("input-number", "InputNumber", "数字输入框"),
            entry!("mentions", "Mentions", "提及"),
            entry!("radio", "Radio", "单选框"),
            entry!("rate", "Rate", "评分"),
            entry!("select", "Select", "选择器"),
            entry!("slider", "Slider", "滑动输入条"),
            entry!("switch", "Switch", "开关"),
            entry!("time-picker", "TimePicker", "时间选择框"),
            entry!("transfer", "Transfer", "穿梭框"),
            entry!("tree-select", "TreeSelect", "树选择"),
            entry!("upload", "Upload", "上传"),
        ],
    },
    ComponentCategory {
        title: "数据展示",
        items: &[
            entry!("avatar", "Avatar", "头像"),
            entry!("badge", "Badge", "徽标数"),
            entry!("calendar", "Calendar", "日历"),
            entry!("card", "Card", "卡片"),
            entry!("carousel", "Carousel", "走马灯"),
            entry!("collapse", "Collapse", "折叠面板"),
            entry!("descriptions", "Descriptions", "描述列表"),
            entry!("empty", "Empty", "空状态"),
            entry!("image", "Image", "图片"),
            entry!("list", "List", "列表"),
            entry!("listy", "Listy", "虚拟列表"),
            entry!("popover", "Popover", "气泡卡片"),
            entry!("qr-code", "QRCode", "二维码"),
            entry!("segmented", "Segmented", "分段控制器"),
            entry!("statistic", "Statistic", "统计数值"),
            entry!("table", "Table", "表格"),
            entry!("tag", "Tag", "标签"),
            entry!("timeline", "Timeline", "时间轴"),
            entry!("tooltip", "Tooltip", "文字提示"),
            entry!("tour", "Tour", "漫游式引导"),
            entry!("tree", "Tree", "树形控件"),
        ],
    },
    ComponentCategory {
        title: "反馈",
        items: &[
            entry!("alert", "Alert", "警告提示"),
            entry!("drawer", "Drawer", "抽屉"),
            entry!("message", "Message", "全局提示"),
            entry!("modal", "Modal", "对话框"),
            entry!("notification", "Notification", "通知提醒框"),
            entry!("popconfirm", "Popconfirm", "气泡确认框"),
            entry!("progress", "Progress", "进度条"),
            entry!("result", "Result", "结果"),
            entry!("skeleton", "Skeleton", "骨架屏"),
            entry!("spin", "Spin", "加载中"),
            entry!("watermark", "Watermark", "水印"),
        ],
    },
    ComponentCategory {
        title: "其他",
        items: &[
            entry!("affix", "Affix", "固钉"),
            entry!("app", "App", "包裹组件"),
            entry!("border-beam", "BorderBeam", "边框流光"),
            entry!("config-provider", "ConfigProvider", "全局化配置"),
            entry!("util", "Util", "工具类"),
        ],
    },
];

/// 按 key 查找组件条目。
pub fn entry(key: &str) -> Option<&'static ComponentEntry> {
    for category in CATEGORIES {
        for entry in category.items {
            if entry.key == key {
                return Some(entry);
            }
        }
    }
    None
}
