use crate::helpers::*;
use crate::ids::ABOMINATION_OF_GUDUL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;

// Abomination of Gudul: Flying
// Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card.
// Morph {2}{B}{G}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABOMINATION_OF_GUDUL,
        "Abomination of Gudul",
        "{3}{B}{G}{U}",
        &["Horror"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            may_draw_then_discard(),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card."),
    )
    .with_ability(Ability::morph("{2}{B}{G}{U}"))
}
