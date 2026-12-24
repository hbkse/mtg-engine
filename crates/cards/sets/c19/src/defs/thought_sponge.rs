use crate::ids::THOUGHT_SPONGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Thought Sponge: Flash
// This creature enters with a number of +1/+1 counters on it equal to the greatest number of cards an opponent has drawn this turn.
// When this creature dies, draw cards equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUGHT_SPONGE,
        "Thought Sponge",
        "{3}{U}",
        &["Sponge"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    // Rule 614.1c: a replacement effect on how it enters.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::GreatestForPlayers {
            players: PlayerRef::EachOpponent,
            amount: Box::new(Amount::count_this_turn(
                EventFilter::new(EventKind::Drew)
                    .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
            )),
        },
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                // Rule 608.2h: its power as it last existed.
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When this creature dies, draw cards equal to its power."),
    )
}
