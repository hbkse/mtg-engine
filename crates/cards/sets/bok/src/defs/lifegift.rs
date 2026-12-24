use crate::ids::LIFEGIFT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Land;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Lifegift: Whenever a land enters, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIFEGIFT, "Lifegift", "{2}{G}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().with_type(Land)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever a land enters, you may gain 1 life."),
    )
}
