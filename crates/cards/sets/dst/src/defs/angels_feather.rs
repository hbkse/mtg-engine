use crate::ids::ANGELS_FEATHER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Angel's Feather: Whenever a player casts a white spell, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ANGELS_FEATHER, "Angel's Feather", "{2}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::White)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever a player casts a white spell, you may gain 1 life."),
    )
}
