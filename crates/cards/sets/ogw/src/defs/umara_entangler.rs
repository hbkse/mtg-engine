use crate::ids::UMARA_ENTANGLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Umara Entangler: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UMARA_ENTANGLER,
        "Umara Entangler",
        "{1}{U}",
        &["Merfolk", "Rogue", "Ally"],
        2,
        1,
    )
    .with_ability(Ability::prowess())
}
