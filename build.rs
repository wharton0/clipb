#[cfg(windows)]
fn main() {
    let mut res = winres::WindowsResource::new();
    
    // Set the icon
    res.set_icon("clipb2.ico");
    
    // Set basic application info
    res.set_version_info(winres::VersionInfo::PRODUCTVERSION, 0x0001000000000000);
    res.set_version_info(winres::VersionInfo::FILEVERSION, 0x0001000000000000);
    
    if let Err(e) = res.compile() {
        eprintln!("Failed to compile resources: {}", e);
    }
}

#[cfg(not(windows))]
fn main() {
    // Do nothing on non-Windows platforms
}