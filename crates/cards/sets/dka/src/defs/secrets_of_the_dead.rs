use crate::ids::SECRETS_OF_THE_DEAD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Secrets of the Dead: Whenever you cast a spell from your graveyard, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SECRETS_OF_THE_DEAD, "Secrets of the Dead", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .cast_from(FilterZone::Graveyard)
                    .you_own(),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a spell from your graveyard, draw a card."),
    )
}
