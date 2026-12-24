use crate::ids::KRAKENS_EYE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Kraken's Eye: Whenever a player casts a blue spell, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KRAKENS_EYE, "Kraken's Eye", "{2}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::Blue)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever a player casts a blue spell, you may gain 1 life."),
    )
}
