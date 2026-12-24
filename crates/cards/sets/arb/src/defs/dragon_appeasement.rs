use crate::helpers::*;
use crate::ids::DRAGON_APPEASEMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Dragon Appeasement: Skip your draw step.
// Whenever you sacrifice a creature, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DRAGON_APPEASEMENT, "Dragon Appeasement", "{3}{B}{R}{G}")
        .with_ability(Ability::Static(StaticAbility::SkipStep {
            who: Who::You,
            step: Step::Draw,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(creatures_you_control()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            )
            .with_text("Whenever you sacrifice a creature, you may draw a card."),
        )
}
