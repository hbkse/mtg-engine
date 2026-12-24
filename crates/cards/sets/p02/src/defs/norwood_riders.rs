use crate::ids::NORWOOD_RIDERS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Norwood Riders: This creature can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NORWOOD_RIDERS, "Norwood Riders", "{3}{G}", &["Elf"], 3, 3)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::MaxBlockers(1),
        }))
}
