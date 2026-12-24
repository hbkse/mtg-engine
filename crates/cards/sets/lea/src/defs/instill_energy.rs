use crate::helpers::*;
use crate::ids::INSTILL_ENERGY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Instill Energy: Enchant creature
// Enchanted creature can attack as though it had haste.
// {0}: Untap enchanted creature. Activate only during your turn and only once each turn.
pub fn card() -> CardDefinition {
    let untap = match activated(
        vec![],
        vec![],
        Effect::Untap(Objects::Attached),
        false,
        false,
        Some(Condition::YourTurn),
    ) {
        Ability::Activated(mut a) => {
            a.once_per_turn = true;
            Ability::Activated(a)
        }
        other => other,
    };
    CardDefinition::aura(
        INSTILL_ENERGY,
        "Instill Energy",
        "{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::AttackAsThoughHaste {
        filter: ObjectFilter::attached(),
        defending: None,
    }))
    .with_ability(untap.with_text(
        "{0}: Untap enchanted creature. Activate only during your turn and only once each turn.",
    ))
}
