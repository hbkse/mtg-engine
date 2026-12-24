use crate::helpers::*;
use crate::ids::VOGAR_NECROPOLIS_TYRANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Vogar, Necropolis Tyrant: Menace
// Whenever another creature dies during your turn, put a +1/+1 counter on Vogar.
// When Vogar dies, draw a card for each +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOGAR_NECROPOLIS_TYRANT,
        "Vogar, Necropolis Tyrant",
        "{3}{B}{B}",
        &["Zombie", "Giant"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::dies(ObjectFilter::creature().other())),
                condition: Condition::YourTurn,
            },
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text(
            "Whenever another creature dies during your turn, put a +1/+1 counter on Vogar.",
        ),
    )
    // Rule 608.2h: the counters it had as it died.
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            },
        )
        .with_text("When Vogar dies, draw a card for each +1/+1 counter on it."),
    )
}
