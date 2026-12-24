use crate::ids::DEADBRIDGE_GOLIATH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Deadbridge Goliath: Scavenge {4}{G}{G}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEADBRIDGE_GOLIATH,
        "Deadbridge Goliath",
        "{2}{G}{G}",
        &["Insect"],
        5,
        5,
    )
    .with_ability(Ability::scavenge("{4}{G}{G}"))
}
