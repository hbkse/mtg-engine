use crate::ids::WYRMS_CROSSING_PATROL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Wyrm's Crossing Patrol: Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WYRMS_CROSSING_PATROL,
        "Wyrm's Crossing Patrol",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(Ability::myriad())
}
