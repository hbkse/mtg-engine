use crate::ids::DRYADS_FAVOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dryad's Favor: Enchant creature
// Enchanted creature has forestwalk. (It can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DRYADS_FAVOR,
        "Dryad's Favor",
        "{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::Forestwalk,
    ))
}
