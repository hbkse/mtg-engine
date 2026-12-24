use crate::ids::IRONHOOF_OX;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ironhoof Ox: This creature can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRONHOOF_OX, "Ironhoof Ox", "{3}{G}{G}", &["Ox"], 4, 4).with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::MaxBlockers(1),
        }),
    )
}
