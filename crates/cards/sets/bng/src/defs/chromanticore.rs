use crate::ids::CHROMANTICORE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Chromanticore: Bestow {2}{W}{U}{B}{R}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Flying, first strike, vigilance, trample, lifelink
// Enchanted creature gets +4/+4 and has flying, first strike, vigilance, trample, and lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHROMANTICORE,
        "Chromanticore",
        "{W}{U}{B}{R}{G}",
        &["Manticore"],
        4,
        4,
    )
    .also_type(CardType::Enchantment)
    .bestow("{2}{W}{U}{B}{R}{G}")
    .with_keywords(&[Flying, FirstStrike, Vigilance, Trample, Lifelink])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 4))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), FirstStrike))
    .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
    .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
    .with_ability(Ability::grant(ObjectFilter::attached(), Lifelink))
}
