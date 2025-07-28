fn main() {
    let mut res = winres::WindowsResource::new();
    res.set_icon("clipb2.ico"); // 图标文件路径
    res.compile().unwrap();
}
