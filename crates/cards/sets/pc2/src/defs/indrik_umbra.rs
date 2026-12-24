use crate::ids::INDRIK_UMBRA;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Indrik Umbra: Enchant creature
// Enchanted creature gets +4/+4 and has first strike, and all creatures able to block it do so.
// Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INDRIK_UMBRA,
        "Indrik Umbra",
        "{4}{G}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 4))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::FirstStrike,
    ))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::AllAbleToBlockDoSo,
    }))
    .with_ability(Ability::umbra_armor())
}
