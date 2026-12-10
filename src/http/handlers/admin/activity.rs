use laravel::auth::Authenticated;
use laravel::view::{View, data, view};

use crate::models::{ActivityLog, User};

use super::ActivityRow;

pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    let logs = ActivityLog::query()
        .order_by(ActivityLog::created_at.desc())
        .order_by(ActivityLog::id.desc())
        .paginate(25)
        .await?
        .map(ActivityRow::from);

    Ok(view(
        "admin.activity.index",
        data! {
            admin_name => user.name.clone(),
            active => "activity",
            logs,
        },
    ))
}
