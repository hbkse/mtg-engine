use crate::helpers::{count, token};
use crate::ids::NO_WITNESSES;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// No Witnesses: Each player who controls the most creatures investigates. Then destroy all creatures. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    // "Each player who controls the most creatures": ties all investigate.
    let creatures_of_that_player =
        || count(ObjectFilter::creature().controlled_by(ControllerFilter::ThatPlayer));
    CardDefinition::sorcery(NO_WITNESSES, "No Witnesses", "{2}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(creatures_of_that_player()),
                            Box::new(Amount::GreatestForPlayers {
                                players: PlayerRef::EachPlayer,
                                amount: Box::new(creatures_of_that_player()),
                            }),
                        ),
                        n: 0,
                    },
                    Effect::create_tokens_for(
                        PlayerRef::ThatPlayer,
                        token("mkm", token_ids::CLUE),
                        Amount::Fixed(1),
                    ),
                )),
            },
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        ]),
    )
}
