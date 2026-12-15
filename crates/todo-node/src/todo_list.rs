use futures::Stream;

use crate::events::{MissedEvents, TodoListEvent, event_stream};
use crate::model::{Todo, TodoId};
use crate::node::TodoNode;
use crate::ops::TodoListOp;

/// The todo list every node on the network shares.
#[derive(Clone)]
pub struct TodoList {
    node: TodoNode,
}

impl TodoList {
    pub(crate) fn new(node: TodoNode) -> Self {
        Self { node }
    }

    pub async fn todos(&self) -> anyhow::Result<Vec<Todo>> {
        self.node.projection().todos().await
    }

    pub async fn add_todo(&self, text: String) -> anyhow::Result<TodoId> {
        let todo = TodoId::random();
        self.publish(TodoListOp::SetTodo {
            todo: todo.clone(),
            text,
        })
        .await?;
        Ok(todo)
    }

    pub async fn update_todo(&self, todo: TodoId, text: String) -> anyhow::Result<()> {
        self.publish(TodoListOp::SetTodo { todo, text }).await
    }

    pub async fn delete_todo(&self, todo: TodoId) -> anyhow::Result<()> {
        self.publish(TodoListOp::DeleteTodo { todo }).await
    }

    pub fn events(
        &self,
    ) -> impl Stream<Item = Result<TodoListEvent, MissedEvents>> + Send + 'static {
        event_stream(&self.node.todo_list_topic().events)
    }

    async fn publish(&self, op: TodoListOp) -> anyhow::Result<()> {
        self.node.todo_list_topic().publish(op).await
    }
}
