use crate::helpers::*;
use crate::ids::DEEPFIRE_ELEMENTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deepfire Elemental: {X}{X}{1}: Destroy target artifact or creature with mana value X.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPFIRE_ELEMENTAL,
        "Deepfire Elemental",
        "{4}{B}{R}",
        &["Elemental"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}{X}{1}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .with_type(CardType::Creature)
                    .mana_value_amount(Amount::X),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{X}{X}{1}: Destroy target artifact or creature with mana value X."),
    )
}
