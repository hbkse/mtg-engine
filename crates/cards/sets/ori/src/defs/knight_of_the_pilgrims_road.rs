use crate::ids::KNIGHT_OF_THE_PILGRIMS_ROAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Knight of the Pilgrim's Road: Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_THE_PILGRIMS_ROAD,
        "Knight of the Pilgrim's Road",
        "{2}{W}",
        &["Human", "Knight"],
        3,
        2,
    )
    .with_ability(Ability::renown(1))
}
