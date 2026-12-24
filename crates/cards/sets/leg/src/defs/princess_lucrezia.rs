use crate::ids::PRINCESS_LUCREZIA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Princess Lucrezia: {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRINCESS_LUCREZIA,
        "Princess Lucrezia",
        "{3}{U}{U}{B}",
        &["Human", "Wizard"],
        5,
        4,
    )
    .legendary()
    .with_ability(Ability::tap_for_mana(ManaType::Blue))
}
