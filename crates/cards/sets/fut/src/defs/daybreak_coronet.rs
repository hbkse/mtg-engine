use crate::ids::DAYBREAK_CORONET;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Daybreak Coronet: Enchant creature with another Aura attached to it
// Enchanted creature gets +3/+3 and has first strike, vigilance, and lifelink. (Damage dealt by the creature also causes its controller to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DAYBREAK_CORONET,
        "Daybreak Coronet",
        "{W}{W}",
        // Rule 303.4: "another" Aura, never the Coronet itself.
        ObjectFilter::creature().has_attached(ObjectFilter::permanent().subtype("Aura").other()),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::FirstStrike,
    ))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
}
