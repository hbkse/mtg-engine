use crate::helpers::*;
use crate::ids::SHANTOTTO_TACTICIAN_MAGICIAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Shantotto, Tactician Magician: Whenever you cast a noncreature spell, Shantotto gets +X/+0 until end of turn, where X is the amount of mana spent to cast that spell. If X is 4 or more, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHANTOTTO_TACTICIAN_MAGICIAN,
        "Shantotto, Tactician Magician",
        "{1}{U}{R}",
        &["Dwarf", "Wizard"],
        0,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::This,
                    power: mana_spent_on(Objects::Triggering),
                    toughness: Amount::Fixed(0),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: mana_spent_on(Objects::Triggering),
                        n: 4,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Whenever you cast a noncreature spell, Shantotto gets +X/+0 until end of turn, where X is the amount of mana spent to cast that spell. If X is 4 or more, draw a card."),
    )
}
