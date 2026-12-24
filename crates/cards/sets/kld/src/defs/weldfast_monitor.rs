use crate::helpers::*;
use crate::ids::WELDFAST_MONITOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Weldfast Monitor: {R}: This creature gains menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WELDFAST_MONITOR,
        "Weldfast Monitor",
        "{3}",
        &["Lizard"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Menace),
        )
        .with_text("{R}: This creature gains menace until end of turn."),
    )
}
