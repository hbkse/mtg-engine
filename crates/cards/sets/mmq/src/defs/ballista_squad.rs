use crate::helpers::*;
use crate::ids::BALLISTA_SQUAD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ballista Squad: {X}{W}, {T}: This creature deals X damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALLISTA_SQUAD,
        "Ballista Squad",
        "{3}{W}",
        &["Human", "Rebel"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}{W}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
        .with_text(
            "{X}{W}, {T}: This creature deals X damage to target attacking or blocking creature.",
        ),
    )
}
