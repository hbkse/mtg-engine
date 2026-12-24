use crate::ids::SERVANT_OF_NEFAROX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Servant of Nefarox: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERVANT_OF_NEFAROX,
        "Servant of Nefarox",
        "{2}{B}",
        &["Human", "Cleric"],
        3,
        1,
    )
    .with_ability(Ability::exalted())
}
