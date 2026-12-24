use crate::ids::HYPNOTIC_SIREN;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Hypnotic Siren: Bestow {5}{U}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Flying
// You control enchanted creature.
// Enchanted creature gets +1/+1 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HYPNOTIC_SIREN, "Hypnotic Siren", "{U}", &["Siren"], 1, 1)
        .also_type(CardType::Enchantment)
        .bestow("{5}{U}{U}")
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
