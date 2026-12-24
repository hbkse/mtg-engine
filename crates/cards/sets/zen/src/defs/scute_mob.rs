use crate::helpers::*;
use crate::ids::SCUTE_MOB;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Scute Mob: At the beginning of your upkeep, if you control five or more lands, put four +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCUTE_MOB, "Scute Mob", "{G}", &["Insect"], 1, 1).with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            control_at_least(
                ObjectFilter::permanent().with_type(CardType::Land),
                5,
            ),
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 4),
        )
        .with_text("At the beginning of your upkeep, if you control five or more lands, put four +1/+1 counters on this creature."),
    )
}
