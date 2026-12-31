use crate::helpers::*;
use crate::ids::SPINNERET_AND_SPIDERLING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Spinneret and Spiderling: Whenever you attack with two or more Spiders, put a +1/+1 counter on Spinneret and Spiderling.
// Whenever Spinneret and Spiderling deals 4 or more damage, exile the top card of your library. Until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINNERET_AND_SPIDERLING,
        "Spinneret and Spiderling",
        "{R}",
        &["Spider", "Human", "Hero"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::attack(Who::You, 1)),
                condition: control_at_least(
                    ObjectFilter::permanent().subtype("Spider").attacking(),
                    2,
                ),
            },
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you attack with two or more Spiders, put a +1/+1 counter on Spinneret and Spiderling."),
    )
    .with_ability(
        Ability::triggered(
            // Rules 120.4d / 603.2c: all the damage it deals at once, once.
            Trigger::deals_damage_at_least(ObjectFilter::attached_self(), 4),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
        )
        .with_text("Whenever Spinneret and Spiderling deals 4 or more damage, exile the top card of your library. Until the end of your next turn, you may play that card."),
    )
}
