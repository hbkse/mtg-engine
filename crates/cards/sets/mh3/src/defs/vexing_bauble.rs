use crate::helpers::*;
use crate::ids::VEXING_BAUBLE;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Vexing Bauble: Whenever a player casts a spell, if no mana was spent to cast it, counter that spell.
// {1}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VEXING_BAUBLE, "Vexing Bauble", "{1}")
        .with_ability(
            Ability::triggered_if(
                Trigger::casts(Who::Any, ObjectFilter::spell()),
                Condition::AmountEquals {
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaSpentToCast,
                    },
                    n: 0,
                },
                vec![],
                Effect::counter(Objects::Triggering),
            )
            .with_text("Whenever a player casts a spell, if no mana was spent to cast it, counter that spell."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, {T}, Sacrifice this artifact: Draw a card."),
        )
}
