use crate::helpers::*;
use crate::ids::EMMARA_TANDRIS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Emmara Tandris: Prevent all damage that would be dealt to creature tokens you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMMARA_TANDRIS,
        "Emmara Tandris",
        "{5}{G}{W}",
        &["Elf", "Shaman"],
        5,
        7,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: Some(creatures_you_control().token(true)),
        from: None,
        to_player: None,
        amount: Default::default(),
    }))
}
