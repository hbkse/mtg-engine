use crate::helpers::*;
use crate::ids::KRAGMA_WARCALLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Kragma Warcaller: Minotaur creatures you control have haste.
// Whenever a Minotaur you control attacks, it gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    let minotaur = || creatures_you_control().subtype("Minotaur");
    CardDefinition::creature(
        KRAGMA_WARCALLER,
        "Kragma Warcaller",
        "{3}{B}{R}",
        &["Minotaur", "Warrior"],
        2,
        3,
    )
    .with_ability(Ability::grant(minotaur(), Keyword::Haste))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(minotaur()),
            vec![],
            Effect::Pump {
                what: Objects::Triggering,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever a Minotaur you control attacks, it gets +2/+0 until end of turn."),
    )
}
