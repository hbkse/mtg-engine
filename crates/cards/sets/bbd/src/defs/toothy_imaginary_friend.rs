use crate::ids::TOOTHY_IMAGINARY_FRIEND;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;

// Toothy, Imaginary Friend: Partner with Pir, Imaginative Rascal (When this creature enters, target player may put Pir into their hand from their library, then shuffle.)
// Whenever you draw a card, put a +1/+1 counter on Toothy.
// When Toothy leaves the battlefield, draw a card for each +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOOTHY_IMAGINARY_FRIEND,
        "Toothy, Imaginary Friend",
        "{3}{U}",
        &["Illusion"],
        1,
        1,
    )
    .legendary()
    // Rule 702.124j.
    .partner_with("Pir, Imaginative Rascal")
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you draw a card, put a +1/+1 counter on Toothy."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            // Rule 608.2h: as it last existed.
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            },
        )
        .with_text("When Toothy leaves the battlefield, draw a card for each +1/+1 counter on it."),
    )
}
