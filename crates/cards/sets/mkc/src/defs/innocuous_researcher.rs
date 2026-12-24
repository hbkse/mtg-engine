use crate::helpers::count;
use crate::ids::INNOCUOUS_RESEARCHER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Innocuous Researcher: Parley — Whenever this creature attacks, each player reveals the top card of their library. For each nonland card revealed this way, you investigate. Then each player draws a card.
// At the beginning of your end step, you may untap all lands you control. If you do, you can't cast spells until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INNOCUOUS_RESEARCHER,
        "Innocuous Researcher",
        "{3}{G}",
        &["Centaur", "Detective"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::EachPlayer,
                    count: Box::new(Amount::Fixed(1)),
                }),
                // The revealed cards are still the top cards; how many are
                // nonland is counted before the first Clue.
                Effect::investigate_by(
                    PlayerRef::Controller,
                    count(
                        ObjectFilter::card_in_library()
                            .not_type(CardType::Land)
                            .with(Predicate::TopOfLibrary),
                    ),
                ),
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("Parley — Whenever this creature attacks, each player reveals the top card of their library. For each nonland card revealed this way, you investigate. Then each player draws a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Untap(Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    )),
                    // Rule 611.2a: whether or not this creature stays.
                    Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                        PlayerRef::Controller,
                        StaticAbility::CantCast {
                            spells: ObjectFilter::spell(),
                            casters: Who::You,
                        },
                    ))),
                ])),
            },
        )
        .with_text("At the beginning of your end step, you may untap all lands you control. If you do, you can't cast spells until your next turn."),
    )
}
