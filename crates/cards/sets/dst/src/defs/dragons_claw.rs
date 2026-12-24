use crate::ids::DRAGONS_CLAW;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Dragon's Claw: Whenever a player casts a red spell, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DRAGONS_CLAW, "Dragon's Claw", "{2}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::Red)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever a player casts a red spell, you may gain 1 life."),
    )
}
