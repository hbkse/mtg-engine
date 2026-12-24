use crate::ids::MOLD_ADDER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Mold Adder: Whenever an opponent casts a blue or black spell, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOLD_ADDER, "Mold Adder", "{G}", &["Fungus", "Snake"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell().color(Color::Blue).color(Color::Black)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::plus_one_counters_on_self(1)),
            },
        ).with_text("Whenever an opponent casts a blue or black spell, you may put a +1/+1 counter on this creature.")
    )
}
