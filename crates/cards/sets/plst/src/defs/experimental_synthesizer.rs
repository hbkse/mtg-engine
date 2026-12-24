use crate::helpers::*;
use crate::ids::EXPERIMENTAL_SYNTHESIZER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};

// Experimental Synthesizer: When this artifact enters or leaves the battlefield, exile the top card of your library. Until end of turn, you may play that card.
// {2}{R}, Sacrifice this artifact: Create a 2/2 white Samurai creature token with vigilance. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EXPERIMENTAL_SYNTHESIZER, "Experimental Synthesizer", "{R}")
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_leaves()]),
                vec![],
                may_play_top(1, None, PlayUntil::EndOfTurn),
            )
            .with_text("When this artifact enters or leaves the battlefield, exile the top card of your library. Until end of turn, you may play that card."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}{R}"), Cost::SacrificeThis],
                vec![],
                Effect::create_tokens(token("neo", token_ids::SAMURAI_2_2_WHITE_VIGILANCE), 1),
            )
            .with_text("{2}{R}, Sacrifice this artifact: Create a 2/2 white Samurai creature token with vigilance. Activate only as a sorcery."),
        )
}
