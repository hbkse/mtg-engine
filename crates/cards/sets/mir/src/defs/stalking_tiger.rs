use crate::ids::STALKING_TIGER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Stalking Tiger: This creature can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STALKING_TIGER, "Stalking Tiger", "{3}{G}", &["Cat"], 3, 3)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::MaxBlockers(1),
        }))
}
