# TODO

> 每个会话只做一个组件：先看 `crates/antd/src/components/` 已有实现（推荐参考 `dropdown.rs` / `menu.rs`），完成组件 + Token + 单元测试 + `apps/demo/src/<key>.rs` + 接入 `main.rs`/`catalog.rs`，最后运行 `cargo check --workspace`、`cargo test -p antd <组件>`、`cargo build -p demo`，回来勾选。

## 下一步

- [ ] 选一个未完成组件按上面的流程实现（优先按下面列表顺序）。

## 组件进度

已完成：

- [x] 通用：Button、FloatButton、Icon、Typography（简化版）
- [x] 布局：Divider、Flex、Grid、Layout、Masonry、Space、Splitter
- [x] 导航：Anchor、Breadcrumb、Dropdown、Menu、Pagination

未完成：

- [ ] 导航：Steps、Tabs
- [ ] 数据录入：AutoComplete、Cascader、Checkbox、ColorPicker、DatePicker、Form、Input、InputNumber、Mentions、Radio、Rate、Select、Slider、Switch、TimePicker、Transfer、TreeSelect、Upload
- [ ] 数据展示：Avatar、Badge、Calendar、Card、Carousel、Collapse、Descriptions、Empty、Image、List、Listy、Popover、QRCode、Segmented、Statistic、Table、Tag、Timeline、Tooltip、Tour、Tree
- [ ] 反馈：Alert、Drawer、Message、Modal、Notification、Popconfirm、Progress、Result、Skeleton、Spin、Watermark
- [ ] 其他：Affix、App、BorderBeam、ConfigProvider、Util

## 已知暂缓

- [ ] Typography：copyable、editable、ellipsis、shimmer 及对应 demo
- [ ] Menu：展开/收起动画（箭头旋转、inline 高度、popup 淡入缩放）
- [ ] 运行 demo 检查各页面在亮色/暗色/紧凑主题下的显示
