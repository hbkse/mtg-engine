use crate::helpers::*;
use crate::ids::FADE_FROM_HISTORY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ControllerFilter;

// Fade from History: Each player who controls an artifact or enchantment creates a 2/2 green Bear creature token. Then destroy all artifacts and enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FADE_FROM_HISTORY, "Fade from History", "{2}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(
                            artifact_or_enchantment().controlled_by(ControllerFilter::ThatPlayer),
                        ),
                        n: 1,
                    },
                    Effect::create_tokens_for(
                        PlayerRef::ThatPlayer,
                        token("bro", token_ids::BEAR_2_2_GREEN),
                        Amount::Fixed(1),
                    ),
                )),
            },
            Effect::Destroy(Objects::Matching(
                artifact_or_enchantment().for_any_player(),
            )),
        ]),
    )
}
