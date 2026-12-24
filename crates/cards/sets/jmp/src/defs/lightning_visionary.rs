use crate::ids::LIGHTNING_VISIONARY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Lightning Visionary: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTNING_VISIONARY,
        "Lightning Visionary",
        "{1}{R}",
        &["Minotaur", "Shaman"],
        2,
        1,
    )
    .with_ability(Ability::prowess())
}
