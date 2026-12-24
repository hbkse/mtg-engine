use crate::ids::CENTAUR_ARCHER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Centaur Archer: {T}: This creature deals 1 damage to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CENTAUR_ARCHER,
        "Centaur Archer",
        "{1}{R}{G}",
        &["Centaur", "Archer"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to target creature with flying."),
    )
}
