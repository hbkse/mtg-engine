use crate::helpers::*;
use crate::ids::ORACLE_OF_NECTARS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Oracle of Nectars: {X}, {T}: You gain X life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORACLE_OF_NECTARS,
        "Oracle of Nectars",
        "{2}{G/W}",
        &["Elf", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{X}")), Cost::Tap],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        )
        .with_text("{X}, {T}: You gain X life."),
    )
}
