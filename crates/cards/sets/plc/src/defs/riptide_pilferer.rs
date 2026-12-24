use crate::helpers::*;
use crate::ids::RIPTIDE_PILFERER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Riptide Pilferer: Whenever this creature deals combat damage to a player, that player discards a card.
// Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIPTIDE_PILFERER,
        "Riptide Pilferer",
        "{1}{U}",
        &["Merfolk", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            discard_for(1, PlayerRef::Triggering),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, that player discards a card.",
        ),
    )
    .with_ability(Ability::morph("{U}"))
}
