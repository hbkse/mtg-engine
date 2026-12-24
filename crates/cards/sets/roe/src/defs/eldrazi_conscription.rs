use crate::ids::ELDRAZI_CONSCRIPTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Eldrazi Conscription: Enchant creature
// Enchanted creature gets +10/+10 and has trample and annihilator 2. (Whenever it attacks, defending player sacrifices two permanents of their choice.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ELDRAZI_CONSCRIPTION,
        "Eldrazi Conscription",
        "{8}",
        ObjectFilter::creature(),
    )
    .also_type(CardType::Kindred)
    .with_subtypes(&["Eldrazi", "Aura"])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 10, 10))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::annihilator(2)),
    }))
}
