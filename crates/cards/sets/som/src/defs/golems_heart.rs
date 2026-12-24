use crate::ids::GOLEMS_HEART;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Golem's Heart: Whenever a player casts an artifact spell, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GOLEMS_HEART, "Golem's Heart", "{2}").with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Any,
                ObjectFilter::spell().with_type(CardType::Artifact),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever a player casts an artifact spell, you may gain 1 life."),
    )
}
