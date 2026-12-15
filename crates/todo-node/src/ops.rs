use serde::{Deserialize, Serialize};

use crate::model::{Profile, TodoId};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ProfileOp {
    SetProfile(Profile),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum TodoListOp {
    SetTodo { todo: TodoId, text: String },
    DeleteTodo { todo: TodoId },
}
