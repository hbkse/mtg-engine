use crate::ids::LURE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lure: Enchant creature. All creatures able to block enchanted creature do so.
pub fn card() -> CardDefinition {
    CardDefinition::aura(LURE, "Lure", "{1}{G}{G}", ObjectFilter::creature()).with_ability(
        // Rule 509.1c: a requirement for every creature able to block it.
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::AllAbleToBlockDoSo,
        }),
    )
}
