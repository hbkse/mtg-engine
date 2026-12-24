use crate::ids::STUNNING_REVERSAL;
use mtg_engine_core::ability::{Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Stunning Reversal: The next time you would lose the game this turn, instead draw seven cards and your life total becomes 1.
// Exile Stunning Reversal.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STUNNING_REVERSAL, "Stunning Reversal", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 614.1a: the next time only, whatever would lose you the
            // game; a concession isn't replaced (104.3a).
            Effect::this_turn_only(StaticAbility::Replace {
                event: ProposedEvent::LoseGame { who: Who::You },
                instead: Instead::NextTimeOnly(Box::new(Instead::Effect(Box::new(Effect::seq(
                    vec![
                        Effect::draw(7),
                        Effect::SetLifeTotal {
                            player: PlayerRef::Controller,
                            amount: Amount::Fixed(1),
                        },
                    ],
                ))))),
            }),
            // Rule 608.2n: exiled as it finishes resolving.
            Effect::exile(Objects::This),
        ]),
    )
}
