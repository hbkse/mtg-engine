use crate::ids::WURMS_TOOTH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Wurm's Tooth: Whenever a player casts a green spell, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WURMS_TOOTH, "Wurm's Tooth", "{2}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::Green)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever a player casts a green spell, you may gain 1 life."),
    )
}
