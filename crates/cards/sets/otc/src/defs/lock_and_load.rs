use crate::helpers::*;
use crate::ids::LOCK_AND_LOAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Lock and Load: Draw a card, then draw a card for each other instant and sorcery spell you've cast this turn.
// Plot {3}{U} (You may pay {3}{U} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LOCK_AND_LOAD, "Lock and Load", "{2}{U}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    // "Other": a copy of this spell counts the spell itself.
                    count: Amount::spells_cast_this_turn(instant_or_sorcery_spell().other()),
                },
            ]),
        )
        .with_ability(Ability::plot("{3}{U}"))
}
