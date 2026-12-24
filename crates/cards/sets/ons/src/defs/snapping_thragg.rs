use crate::helpers::*;
use crate::ids::SNAPPING_THRAGG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Snapping Thragg: Whenever this creature deals combat damage to a player, you may have it deal 3 damage to target creature that player controls.
// Morph {4}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNAPPING_THRAGG,
        "Snapping Thragg",
        "{4}{R}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![creature_that_player_controls()],
            may(Effect::damage(3, 0)),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may have it deal 3 damage to target creature that player controls."),
    )
    .with_ability(Ability::morph("{4}{R}{R}"))
}
