use crate::ids::HATCHING_PLANS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hatching Plans: When this enchantment is put into a graveyard from the battlefield, draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HATCHING_PLANS, "Hatching Plans", "{1}{U}").with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::attached_self(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::draw(3),
        )
        .with_text(
            "When this enchantment is put into a graveyard from the battlefield, draw three cards.",
        ),
    )
}
