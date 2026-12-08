use super::LogAction;

pub fn initlog(header_bytes: u32, block_bytes: u32) -> Option<[LogAction; 5]> {
    if header_bytes >= block_bytes {
        return None;
    }
    
    Some([
        LogAction::InitLock,
        LogAction::LoadGeometry,
        LogAction::Recover,
        LogAction::Stop,
        LogAction::Stop,
    ])
}
