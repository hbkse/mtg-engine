use crate::ids::SIGHTLESS_BRAWLER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Sightless Brawler: Bestow {4}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// This creature can't attack alone.
// Enchanted creature gets +3/+2 and can't attack alone.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGHTLESS_BRAWLER,
        "Sightless Brawler",
        "{1}{W}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .also_type(CardType::Enchantment)
    .bestow("{4}{W}")
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_alone(),
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::cant_attack_alone(),
    }))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 2))
}
