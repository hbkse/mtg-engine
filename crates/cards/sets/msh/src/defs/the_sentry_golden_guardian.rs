use crate::helpers::*;
use crate::ids::THE_SENTRY_GOLDEN_GUARDIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// The Sentry, Golden Guardian: Flying, vigilance, indestructible
// When The Sentry enters, target opponent creates The Void, a legendary 5/5 black Horror Villain creature token with flying, indestructible, and "The Void attacks each combat if able."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_SENTRY_GOLDEN_GUARDIAN,
        "The Sentry, Golden Guardian",
        "{3}{W}",
        &["Human", "Hero"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Flying, Vigilance, Indestructible])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::CreateTokens {
                player: PlayerRef::Target(0),
                token: Box::new(token("msh", token_ids::THE_VOID)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("When The Sentry enters, target opponent creates The Void, a legendary 5/5 black Horror Villain creature token with flying, indestructible, and \"The Void attacks each combat if able.\""),
    )
}
