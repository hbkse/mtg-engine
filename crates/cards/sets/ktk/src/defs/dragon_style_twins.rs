use crate::ids::DRAGON_STYLE_TWINS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Dragon-Style Twins: Double strike
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGON_STYLE_TWINS,
        "Dragon-Style Twins",
        "{3}{R}{R}",
        &["Human", "Monk"],
        3,
        3,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::prowess())
}
