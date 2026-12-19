//! Central modal `DialogHost` mounting active business dialogs, queued `DuplicateUrlModal`, and
//! `PowerCountdownModal`.

pub mod add_download;
pub mod add_media;
pub mod batch_io;
pub mod batch_ops;
pub mod clipboard_import;
pub mod task_properties;
pub mod update_and_power;

#[cfg(test)]
mod tests;

use adm_desktop_core::state::ActiveDialog;
use ironside_core::component::{BuildContext, Component, WidgetNode};

use crate::context::AppCtx;
use crate::ui::publish::PublishDraftDialog;
use add_download::AddDownloadDialog;
use add_media::AddMediaDialog;
use batch_io::BatchIoDialog;
use batch_ops::{BatchSaveDirDialog, DeleteTasksDialog, DuplicateUrlModal};
use clipboard_import::ClipboardImportDialog;
use task_properties::TaskPropertiesDialog;
use update_and_power::{PowerCountdownModal, UpdateAvailableModal};

pub struct DialogHost {
    pub ctx: AppCtx,
}

impl DialogHost {
    pub fn new(ctx: AppCtx) -> Self {
        Self { ctx }
    }
}

impl Component for DialogHost {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let st = self.ctx.state.get();
        let mut children = Vec::new();

        if let Some(dialog) = st.ui.active_dialog.clone() {
            let node = match dialog {
                ActiveDialog::AddDownload { initial_url } => {
                    WidgetNode::component(AddDownloadDialog::new(self.ctx.clone(), initial_url))
                }
                ActiveDialog::AddMedia { initial_url } => {
                    WidgetNode::component(AddMediaDialog::new(self.ctx.clone(), initial_url))
                }
                ActiveDialog::TaskProperties { task_id } => {
                    WidgetNode::component(TaskPropertiesDialog::new(self.ctx.clone(), task_id))
                }
                ActiveDialog::ClipboardImport => {
                    WidgetNode::component(ClipboardImportDialog::new(self.ctx.clone()))
                }
                ActiveDialog::BatchIo { initial_tab } => {
                    WidgetNode::component(BatchIoDialog::new(self.ctx.clone(), initial_tab))
                }
                ActiveDialog::BatchSaveDir { task_ids } => {
                    WidgetNode::component(BatchSaveDirDialog::new(self.ctx.clone(), task_ids))
                }
                ActiveDialog::DeleteTasks { task_ids } => {
                    WidgetNode::component(DeleteTasksDialog::new(self.ctx.clone(), task_ids))
                }
                ActiveDialog::PublishDraft(seed) => {
                    WidgetNode::component(PublishDraftDialog::new(self.ctx.clone(), seed))
                }
                ActiveDialog::UpdateAvailable => {
                    WidgetNode::component(UpdateAvailableModal::new(self.ctx.clone()))
                }
            };
            children.push(node);
        }

        if let Some(pending) = st.pending_duplicates.first().cloned() {
            children.push(WidgetNode::component(DuplicateUrlModal::new(
                self.ctx.clone(),
                pending,
            )));
        }

        if st.power_countdown.is_some() {
            children.push(WidgetNode::component(PowerCountdownModal::new(
                self.ctx.clone(),
            )));
        }

        if children.is_empty() {
            WidgetNode::empty()
        } else {
            WidgetNode::container(children)
        }
    }
}
