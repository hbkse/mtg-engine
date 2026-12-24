use crate::helpers::*;
use crate::ids::AMBASSADOR_KEHLEYR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Ambassador K'Ehleyr: Vigilance
// Parley — At the beginning of combat on your turn, each player reveals the top card of their library, then draws a card. For each nonland card revealed this way, put a +1/+1 counter on Ambassador K'Ehleyr.
pub fn card() -> CardDefinition {
    let tops = || Objects::TopOfLibrary {
        of: PlayerRef::EachPlayer,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        AMBASSADOR_KEHLEYR,
        "Ambassador K'Ehleyr",
        "{2}{W}",
        &["Klingon", "Human", "Advisor"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(tops()).named("revealed"),
                // Rule 608.2h: counted while the revealed cards are still
                // where they were revealed.
                Effect::call_amount(
                    "nonland cards",
                    count(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .not_type(CardType::Land)
                            .among(Objects::named("revealed")),
                    ),
                ),
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(1),
                },
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::named("nonland cards"),
                },
            ]),
        )
        .with_text("Parley — At the beginning of combat on your turn, each player reveals the top card of their library, then draws a card. For each nonland card revealed this way, put a +1/+1 counter on Ambassador K'Ehleyr."),
    )
}
