use crate::helpers::*;
use crate::ids::HEADHUNTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Headhunter: Whenever this creature deals combat damage to a player, that player discards a card.
// Morph {B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEADHUNTER,
        "Headhunter",
        "{1}{B}",
        &["Human", "Cleric"],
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
    .with_ability(Ability::morph("{B}"))
}
