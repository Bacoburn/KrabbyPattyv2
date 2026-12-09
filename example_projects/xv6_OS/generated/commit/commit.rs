use super::LogAction;

pub fn commit(count: i32) -> [LogAction; 5] {
    if count <= 0 {
        return [LogAction::Stop; 5];
    }
    
    [
        LogAction::WriteLog,
        LogAction::WriteHead,
        LogAction::InstallTrans,
        LogAction::ClearCount,
        LogAction::WriteHead,
    ]
}
