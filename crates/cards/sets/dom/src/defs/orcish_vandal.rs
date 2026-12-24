use crate::ids::ORCISH_VANDAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Orcish Vandal: {T}, Sacrifice an artifact: This creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORCISH_VANDAL,
        "Orcish Vandal",
        "{1}{R}",
        &["Orc", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{T}, Sacrifice an artifact: This creature deals 2 damage to any target."),
    )
}
