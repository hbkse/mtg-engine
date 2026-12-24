use crate::ids::SISTERS_OF_THE_FLAME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Sisters of the Flame: {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SISTERS_OF_THE_FLAME,
        "Sisters of the Flame",
        "{1}{R}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Red))
}
