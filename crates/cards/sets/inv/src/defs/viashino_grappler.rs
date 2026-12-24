use crate::helpers::*;
use crate::ids::VIASHINO_GRAPPLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Viashino Grappler: {G}: This creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_GRAPPLER,
        "Viashino Grappler",
        "{2}{R}",
        &["Lizard"],
        3,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Trample),
        )
        .with_text("{G}: This creature gains trample until end of turn."),
    )
}
