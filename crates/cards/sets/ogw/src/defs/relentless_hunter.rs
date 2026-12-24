use crate::helpers::*;
use crate::ids::RELENTLESS_HUNTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Relentless Hunter: {1}{R}{G}: This creature gets +1/+1 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RELENTLESS_HUNTER,
        "Relentless Hunter",
        "{1}{R}{G}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 1),
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            ]),
        )
        .with_text("{1}{R}{G}: This creature gets +1/+1 and gains trample until end of turn."),
    )
}
