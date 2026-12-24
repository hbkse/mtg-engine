use crate::helpers::*;
use crate::ids::BLOODHALL_OOZE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Bloodhall Ooze: At the beginning of your upkeep, if you control a black permanent, you may put a +1/+1 counter on this creature.
// At the beginning of your upkeep, if you control a green permanent, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    let grow = |color: Color, text: &str| {
        Ability::triggered_if(
            Trigger::your_upkeep(),
            you_control_one(ObjectFilter::permanent().color(color)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::plus_one_counters_on_self(1)),
            },
        )
        .with_text(text)
    };
    CardDefinition::creature(BLOODHALL_OOZE, "Bloodhall Ooze", "{R}", &["Ooze"], 1, 1)
        .with_ability(grow(Color::Black, "At the beginning of your upkeep, if you control a black permanent, you may put a +1/+1 counter on this creature."))
        .with_ability(grow(Color::Green, "At the beginning of your upkeep, if you control a green permanent, you may put a +1/+1 counter on this creature."))
}
