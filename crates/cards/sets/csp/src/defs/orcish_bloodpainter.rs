use crate::ids::ORCISH_BLOODPAINTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Orcish Bloodpainter: {T}, Sacrifice a creature: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORCISH_BLOODPAINTER,
        "Orcish Bloodpainter",
        "{2}{R}",
        &["Orc", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}, Sacrifice a creature: This creature deals 1 damage to any target."),
    )
}
