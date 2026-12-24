use crate::ids::FEMEREF_ARCHERS;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Femeref Archers: {T}: This creature deals 4 damage to target attacking creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEMEREF_ARCHERS,
        "Femeref Archers",
        "{2}{G}",
        &["Human", "Archer"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().with_keyword(Flying),
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(4),
            },
        )
        .with_text("{T}: This creature deals 4 damage to target attacking creature with flying."),
    )
}
