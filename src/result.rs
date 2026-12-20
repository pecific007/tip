#[derive(Debug, Clone, PartialEq)]
pub enum CursorRes {
    CreateTip,
    CreateProject,
    ShowAll,
    ShowWhere,
    UpdateWhere,
    DeleteWhere,
}

impl CursorRes {
    pub fn print(&self) {
        match self {
            Self::CreateTip => {
                println!("Created new tip");
            }
            Self::CreateProject => {
                println!("Created new project");
            }
            Self::ShowAll => {
                println!("Results:");
            }
            Self::ShowWhere => {
                println!("Results:");
            }
            Self::UpdateWhere => {
                println!("Updated tip file(s)");
            }
            Self::DeleteWhere => {
                println!("Deleted tip file(s)");
            }
        }
    }
}
