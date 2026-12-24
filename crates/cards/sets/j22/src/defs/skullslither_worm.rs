use crate::helpers::*;
use crate::ids::SKULLSLITHER_WORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Skullslither Worm: When this creature enters, each opponent discards a card. For each opponent who can't, put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKULLSLITHER_WORM, "Skullslither Worm", "{3}{B}", &["Worm"], 3, 3)
        .with_ability(Ability::when_enters(Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(ObjectFilter::card_in_hand().with(Predicate::Owner(ControllerFilter::ThatPlayer))),
                    n: 1,
                },
                discard_for(1, PlayerRef::ThatPlayer),
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
            )),
        }).with_text("When this creature enters, each opponent discards a card. For each opponent who can't, put two +1/+1 counters on this creature."))
}
