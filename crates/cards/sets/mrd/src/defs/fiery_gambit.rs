use crate::helpers::*;
use crate::ids::FIERY_GAMBIT;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::TargetSpec;

// Fiery Gambit: Flip a coin until you lose a flip or choose to stop flipping. If you lose a flip, Fiery Gambit has no effect. If you win one or more flips, Fiery Gambit deals 3 damage to target creature. If you win two or more flips, Fiery Gambit deals 6 damage to each opponent. If you win three or more flips, draw nine cards and untap all lands you control.
pub fn card() -> CardDefinition {
    let flips = |won: bool| Amount::CountEvents {
        event: EventFilter::won_flip(Who::You, won),
        window: Window::ThisResolution,
    };
    let if_won = |n: i32, effect: Effect| {
        Effect::when(
            Condition::AmountAtLeast {
                amount: flips(true),
                n,
            },
            effect,
        )
    };
    CardDefinition::sorcery(FIERY_GAMBIT, "Fiery Gambit", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Process(Box::new(Effect::flip_coin(
                Some(Effect::Optional {
                    effect: Box::new(Effect::RepeatProcess),
                }),
                None,
            ))),
            // Rule 608.2c: a flip lost is the last one.
            Effect::when(
                Condition::AmountEquals {
                    amount: flips(false),
                    n: 0,
                },
                Effect::seq(vec![
                    if_won(1, Effect::damage(3, DamageTo::Target(0))),
                    if_won(
                        2,
                        Effect::damage(6, DamageTo::Players(PlayerRef::EachOpponent)),
                    ),
                    if_won(
                        3,
                        Effect::seq(vec![
                            Effect::draw(9),
                            Effect::Untap(Objects::Matching(land().you_control())),
                        ]),
                    ),
                ]),
            ),
        ]),
    )
}
