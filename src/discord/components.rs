use crate::error::{BotError, Result};

/// Placeholder module for temporary views and modals.
///
/// The Python bot only uses ephemeral/temporary views, so this module keeps the
/// scaffolding for `custom_id` parsing and authorisation without adding
/// persistent-state machinery yet.
pub struct ComponentRouter;

impl ComponentRouter {
    /// Parse a `custom_id` and dispatch to the correct temporary handler.
    pub fn parse(custom_id: &str) -> Result<ComponentAction> {
        let parts: Vec<&str> = custom_id.split(':').collect();
        match parts.as_slice() {
            ["confirm", action, id] => Ok(ComponentAction::Confirm {
                action: action.to_string(),
                id: id.to_string(),
            }),
            ["page", scope, index] => {
                let index = index
                    .parse::<usize>()
                    .map_err(|_| BotError::InvalidInput("página inválida".into()))?;
                Ok(ComponentAction::Page {
                    scope: scope.to_string(),
                    index,
                })
            }
            _ => Err(BotError::InvalidInput("componente no reconocido".into())),
        }
    }
}

#[derive(Debug, Clone)]
pub enum ComponentAction {
    Confirm { action: String, id: String },
    Page { scope: String, index: usize },
}

/// Authorisation helper: only the original invoker may interact.
pub fn is_authorised(interaction_user_id: u64, original_user_id: u64) -> Result<()> {
    if interaction_user_id == original_user_id {
        Ok(())
    } else {
        Err(BotError::PermissionDenied)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_confirm() {
        let action = ComponentRouter::parse("confirm:clear:123").unwrap();
        assert!(matches!(
            action,
            ComponentAction::Confirm { action, id } if action == "clear" && id == "123"
        ));
    }

    #[test]
    fn parse_page() {
        let action = ComponentRouter::parse("page:help:2").unwrap();
        assert!(matches!(
            action,
            ComponentAction::Page { scope, index } if scope == "help" && index == 2
        ));
    }

    #[test]
    fn parse_unknown() {
        assert!(ComponentRouter::parse("foo").is_err());
    }
}
