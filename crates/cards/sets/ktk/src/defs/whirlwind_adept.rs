use crate::ids::WHIRLWIND_ADEPT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Whirlwind Adept: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHIRLWIND_ADEPT,
        "Whirlwind Adept",
        "{4}{U}",
        &["Djinn", "Monk"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(Ability::prowess())
}
