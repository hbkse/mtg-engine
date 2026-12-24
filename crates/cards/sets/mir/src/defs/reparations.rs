use crate::helpers::*;
use crate::ids::REPARATIONS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Reparations: Whenever an opponent casts a spell that targets you or a creature you control, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REPARATIONS, "Reparations", "{1}{W}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Opponent,
                ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().targeting_player(ControllerFilter::You),
                    ObjectFilter::spell().targeting(creatures_you_control()),
                ]),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever an opponent casts a spell that targets you or a creature you control, you may draw a card."),
    )
}
