use chrono::NaiveDate;
use poise::serenity_prelude as serenity;

use crate::app::Data;
use crate::discord::responses;
use crate::error::{BotError, Result};
use crate::integrations::images;
use crate::persistence::relationships as rel;

async fn member_or_author(
    ctx: crate::discord::Context<'_>,
    member: Option<serenity::Member>,
) -> Result<serenity::Member> {
    if let Some(member) = member {
        return Ok(member);
    }
    ctx.author_member()
        .await
        .map(|m| m.into_owned())
        .ok_or_else(|| BotError::InvalidInput("Usuario no encontrado en el servidor.".into()))
}

#[poise::command(
    slash_command,
    prefix_command,
    aliases("instagram", "insta"),
    user_cooldown = 5,
    category = "Social",
    description_localized("es-ES", "Muestra el Instagram de alguien")
)]
pub async fn ig(
    ctx: crate::discord::Context<'_>,
    #[description_localized("es-ES", "Nombre de usuario de Instagram (sin @)")] usuario: String,
) -> Result<()> {
    let username = usuario.trim().trim_start_matches('@');
    if username.is_empty() {
        return responses::reply_ephemeral(ctx, "❌ Especifica un nombre de usuario.").await;
    }
    let embed = responses::embed_colored(format!("📷 @{username}"), responses::colors::LOVE)
        .description(format!(
            "[Abrir perfil de Instagram](https://instagram.com/{username})"
        ))
        .footer(serenity::CreateEmbedFooter::new("Instagram"));
    responses::reply_embed(ctx, embed).await
}

#[poise::command(
    slash_command,
    prefix_command,
    aliases("profile"),
    user_cooldown = 10,
    category = "Social",
    description_localized("es-ES", "Muestra el perfil de pareja si estás casado")
)]
pub async fn perfil(
    ctx: crate::discord::Context<'_>,
    #[description_localized("es-ES", "Usuario del que quieres ver el perfil")] usuario: Option<
        serenity::Member,
    >,
) -> Result<()> {
    let data = ctx.data();
    let target = member_or_author(ctx, usuario).await?;
    let target_id = target.user.id.get() as i64;

    let Some(partner_id) = rel::get_partner(&data.pool, target_id).await? else {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "💔 Sin pareja",
                format!(
                    "{} no está casado/a aún. Usa `/casamiento` para casarte.",
                    target.display_name()
                ),
            ),
        )
        .await;
    };

    let state = rel::marriage_state(&data.pool, target_id, partner_id).await?;
    let kiss = rel::kiss_stats(&data.pool, target_id, partner_id).await?;
    let hug = rel::hug_stats(&data.pool, target_id, partner_id).await?;
    let today = rel::bogota_date();

    let partner_member = ctx
        .guild_id()
        .and_then(|g| ctx.cache().guild(g))
        .and_then(|g| {
            g.members
                .get(&serenity::UserId::new(partner_id as u64))
                .cloned()
        });
    let partner_name = partner_member
        .as_ref()
        .map(|m| m.display_name().to_string())
        .unwrap_or_else(|| format!("Usuario {partner_id}"));

    let mut embed = responses::embed_colored(
        format!("💕 {}  ×  {partner_name}", target.display_name()),
        responses::colors::LOVE,
    );

    let avatar1 = target
        .user
        .avatar_url()
        .unwrap_or_else(|| target.user.default_avatar_url());
    let avatar2 = partner_member.as_ref().and_then(|m| {
        m.user
            .avatar_url()
            .or_else(|| Some(m.user.default_avatar_url()))
    });

    match images::generate_profile(&data.http, &avatar1, avatar2.as_deref()).await {
        Ok(bytes) => {
            embed = embed.image("attachment://profile.png");
            let married = state.married_at.clone().unwrap_or_default();
            let together = NaiveDate::parse_from_str(married.get(..10).unwrap_or(""), "%Y-%m-%d")
                .ok()
                .map(|d| (today - d).num_days())
                .unwrap_or(0);
            embed = embed
                .field(
                    "💍 Casados",
                    format!(
                        "<@{}>  ×  <@{}>\nDesde: `{married}`\n**{together}** días juntos 💕",
                        target_id, partner_id
                    ),
                    false,
                )
                .field(
                    "💋 Besos",
                    format!(
                        "**Total:** {}\n**Racha:** {} días",
                        kiss.total_kisses, kiss.current_streak
                    ),
                    true,
                )
                .field("🤗 Abrazos", format!("**Total:** {}", hug.total_hugs), true);

            if let Some(last) = kiss.last_kiss_date {
                let diff = (today - last).num_days();
                let last_text = if diff == 0 {
                    "Hoy 💋".to_string()
                } else if diff == 1 {
                    "Ayer 💋".to_string()
                } else {
                    format!("Hace **{diff}** días")
                };
                embed = embed.field("🕐 Último beso", last_text, true);
            }

            let phrase = state
                .love_phrase
                .clone()
                .unwrap_or_else(|| "`/frase <texto>` — Establece tu frase de amor".into());
            embed = embed.field("💖 Frase de amor", phrase, false);
            responses::reply_file(ctx, embed, bytes, "profile.png").await
        }
        Err(_) => {
            embed = embed.image(images::PROFILE_BG);
            responses::reply_embed(ctx, embed).await
        }
    }
}

#[poise::command(
    slash_command,
    prefix_command,
    aliases("lovephrase"),
    user_cooldown = 300,
    category = "Social",
    description_localized("es-ES", "Establece la frase de amor de tu relación")
)]
pub async fn frase(
    ctx: crate::discord::Context<'_>,
    #[description_localized("es-ES", "La frase de amor")]
    #[rest]
    texto: String,
) -> Result<()> {
    let texto = texto.trim().to_string();
    if texto.chars().count() > 200 {
        return responses::reply_ephemeral(
            ctx,
            "❌ La frase es muy larga (máximo 200 caracteres).",
        )
        .await;
    }
    let data = ctx.data();
    let user_id = ctx.author().id.get() as i64;
    let Some(partner_id) = rel::get_partner(&data.pool, user_id).await? else {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "💔 Sin pareja",
                "No estás casado. Usa `/casamiento` para casarte.",
            ),
        )
        .await;
    };
    rel::set_love_phrase(&data.pool, user_id, partner_id, &texto).await?;
    let embed = responses::embed_colored("💖 Frase guardada", responses::colors::LOVE)
        .description(format!("Tu frase de amor es:\n*“{texto}”*"));
    responses::reply_embed(ctx, embed).await
}

pub fn command_tree() -> Vec<poise::Command<Data, crate::error::BotError>> {
    vec![ig(), perfil(), frase()]
}
