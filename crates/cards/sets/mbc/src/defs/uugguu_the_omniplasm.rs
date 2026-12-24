use crate::helpers::*;
use crate::ids::UUGGUU_THE_OMNIPLASM;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Uugguu, the Omniplasm: Whenever another nontoken Ooze creature you control dies, create two tokens that are copies of that creature, except they're 2/2 and they aren't legendary.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UUGGUU_THE_OMNIPLASM,
        "Uugguu, the Omniplasm",
        "{B}{G}{U}",
        &["Ooze"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().subtype("Ooze").token(false).other()),
            vec![],
            // Rules 707.2, 608.2h: the creature as it last existed on the battlefield.
            Effect::CreateTokenCopies {
                tapped: false,
                attached_to: None,
                of: Objects::Triggering,
                count: Amount::Fixed(2),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions {
                    power_toughness: Some((2, 2)),
                    not_legendary: true,
                    ..Default::default()
                },
            },
        )
        .with_text("Whenever another nontoken Ooze creature you control dies, create two tokens that are copies of that creature, except they're 2/2 and they aren't legendary."),
    )
}
