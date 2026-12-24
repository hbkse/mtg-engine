use crate::helpers::*;
use crate::ids::BREATH_OF_THE_SLEEPLESS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Breath of the Sleepless: You may cast Spirit spells as though they had flash.
// Whenever you cast a creature spell during an opponent's turn, tap up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BREATH_OF_THE_SLEEPLESS, "Breath of the Sleepless", "{3}{U}")
        .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell().subtype("Spirit"),
        }))
        // Rule 603.2: "during an opponent's turn" is part of the trigger event
        // (two players: not your turn).
        .with_ability(
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::casts(
                        Who::You,
                        ObjectFilter::spell().with_type(CardType::Creature),
                    )),
                    condition: Condition::Not(Box::new(Condition::YourTurn)),
                },
                vec![TargetSpec::creature().optional()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("Whenever you cast a creature spell during an opponent's turn, tap up to one target creature."),
        )
}
