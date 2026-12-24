use crate::ids::HOPEFUL_EIDOLON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Hopeful Eidolon: Bestow {3}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// Enchanted creature gets +1/+1 and has lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOPEFUL_EIDOLON, "Hopeful Eidolon", "{W}", &["Spirit"], 1, 1)
        .also_type(CardType::Enchantment)
        .bestow("{3}{W}")
        .with_keywords(&[Lifelink])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Lifelink))
}
