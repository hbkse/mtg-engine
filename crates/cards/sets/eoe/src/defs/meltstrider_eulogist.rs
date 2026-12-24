use crate::ids::MELTSTRIDER_EULOGIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Meltstrider Eulogist: Whenever a creature you control with a +1/+1 counter on it dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MELTSTRIDER_EULOGIST,
        "Meltstrider Eulogist",
        "{2}{G}",
        &["Insect", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::creature()
                    .you_control()
                    .with_counter(CounterKind::PlusOnePlusOne),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control with a +1/+1 counter on it dies, draw a card."),
    )
}
