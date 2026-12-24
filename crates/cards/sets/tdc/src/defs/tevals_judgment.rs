use crate::helpers::*;
use crate::ids::TEVALS_JUDGMENT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Teval's Judgment: Whenever one or more cards leave your graveyard, choose one that hasn't been chosen this turn —
// • Draw a card.
// • Create a Treasure token.
// • Create a 2/2 black Zombie Druid creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TEVALS_JUDGMENT, "Teval's Judgment", "{2}{B}").with_ability(
        Ability::triggered_modal(
            cards_leave_your_graveyard(),
            None,
            vec![
                (vec![], Effect::draw(1)),
                (
                    vec![],
                    Effect::create_tokens(token("tdm", token_ids::TREASURE), 1),
                ),
                (
                    vec![],
                    Effect::create_tokens(token("tdm", token_ids::ZOMBIE_DRUID), 1),
                ),
            ],
            false,
        )
        .modes_once_each_turn()
        .with_text("Whenever one or more cards leave your graveyard, choose one that hasn't been chosen this turn —"),
    )
}
