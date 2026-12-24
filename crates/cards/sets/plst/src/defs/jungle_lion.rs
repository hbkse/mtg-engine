use crate::ids::JUNGLE_LION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Jungle Lion: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JUNGLE_LION, "Jungle Lion", "{G}", &["Cat"], 2, 1).with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }),
    )
}
