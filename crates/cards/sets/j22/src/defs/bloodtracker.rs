use crate::helpers::*;
use crate::ids::BLOODTRACKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Bloodtracker: Flying
// {B}, Pay 2 life: Put a +1/+1 counter on this creature.
// When this creature leaves the battlefield, draw a card for each +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODTRACKER,
        "Bloodtracker",
        "{3}{B}",
        &["Vampire", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::PayLife(2)],
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("{B}, Pay 2 life: Put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            },
        )
        .with_text(
            "When this creature leaves the battlefield, draw a card for each +1/+1 counter on it.",
        ),
    )
}
