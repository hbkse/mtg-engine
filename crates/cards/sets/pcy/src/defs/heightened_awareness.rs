use crate::ids::HEIGHTENED_AWARENESS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Heightened Awareness: As this enchantment enters, discard your hand.
// At the beginning of your draw step, draw an additional card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HEIGHTENED_AWARENESS, "Heightened Awareness", "{3}{U}{U}")
        // Rule 614.1c: an action performed as it enters.
        .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
            effect: Box::new(Effect::Discard {
                player: PlayerRef::Controller,
                count: None,
            }),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Draw, Who::You),
                vec![],
                Effect::draw(1),
            )
            .with_text("At the beginning of your draw step, draw an additional card."),
        )
}
