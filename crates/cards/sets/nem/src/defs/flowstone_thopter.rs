use crate::helpers::*;
use crate::ids::FLOWSTONE_THOPTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Flowstone Thopter: {1}: This creature gets +1/-1 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOWSTONE_THOPTER,
        "Flowstone Thopter",
        "{7}",
        &["Thopter"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, -1),
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            ]),
        )
        .with_text("{1}: This creature gets +1/-1 and gains flying until end of turn."),
    )
}
