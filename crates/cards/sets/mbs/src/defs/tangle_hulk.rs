use crate::helpers::*;
use crate::ids::TANGLE_HULK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Tangle Hulk: {2}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TANGLE_HULK,
        "Tangle Hulk",
        "{5}",
        &["Phyrexian", "Beast"],
        5,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{2}{G}: Regenerate this creature."),
    )
}
