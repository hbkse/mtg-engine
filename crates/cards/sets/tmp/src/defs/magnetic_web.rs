use crate::helpers::*;
use crate::ids::MAGNETIC_WEB;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Magnetic Web: If a creature with a magnet counter on it attacks, all creatures with magnet counters on them attack if able.
// Whenever a creature with a magnet counter on it attacks, all creatures with magnet counters on them block that creature this turn if able.
// {1}, {T}: Put a magnet counter on target creature.
pub fn card() -> CardDefinition {
    let magnetized = || ObjectFilter::creature().with_counter(named("magnet"));
    CardDefinition::artifact(MAGNETIC_WEB, "Magnetic Web", "{2}")
        // Rule 508.1d.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: magnetized(),
            restriction: Restriction::AttacksIfAbleIfAnyAttacks(magnetized()),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(magnetized()),
                vec![],
                Effect::must_block(Objects::Matching(magnetized()), Objects::Triggering),
            )
            .with_text("Whenever a creature with a magnet counter on it attacks, all creatures with magnet counters on them block that creature this turn if able."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::creature()],
                put_counters(Objects::Target(0), named("magnet"), 1),
            )
            .with_text("{1}, {T}: Put a magnet counter on target creature."),
        )
}
