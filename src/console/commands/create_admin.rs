use laravel::console::{Console, clap};
use laravel::model::create;

use crate::models::User;

#[derive(clap::Parser)]
#[command(name = "bcv:admin")]
pub struct CreateAdmin {
    #[arg(long)]
    name: Option<String>,

    #[arg(long)]
    email: Option<String>,

    #[arg(long)]
    password: Option<String>,
}

#[laravel::console::command]
impl CreateAdmin {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let name = match self.name {
            Some(name) => name,
            None => console.ask("Nombre del administrador: ").await?,
        };

        let email = match self.email {
            Some(email) => email.trim().to_lowercase(),
            None => console.ask("Email: ").await?.trim().to_lowercase(),
        };

        if !email.contains('@') {
            return Err(laravel::Error::msg("El email no es válido."));
        }

        let password = match self.password {
            Some(password) => password,
            None => console.password("Contraseña: ").required(true).await?,
        };

        if let Some(mut user) = User::first_where(User::email.eq(&email)).await? {
            user.update()
                .name(name)
                .email(email)
                .password(password)
                .email_verified_at(laravel::now())
                .active(true)
                .await?;

            console.success("Administrador actualizado.");
        } else {
            create!(User {
                name,
                email,
                email_verified_at: laravel::now(),
                password,
                active: true,
            })
            .await?;

            console.success("Administrador creado.");
        }

        Ok(())
    }
}
