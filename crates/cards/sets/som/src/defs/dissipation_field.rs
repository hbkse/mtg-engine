use crate::ids::DISSIPATION_FIELD;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Dissipation Field: Whenever a permanent deals damage to you, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DISSIPATION_FIELD, "Dissipation Field", "{2}{U}{U}").with_ability(
        // Once for each source (rule 603.2c).
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent(),
                None,
                DamageRecipient::Player(Who::You),
            ),
            vec![],
            // Rule 400.7: only if it is still the same permanent on the
            // battlefield.
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
            )),
        )
        .with_text("Whenever a permanent deals damage to you, return it to its owner's hand."),
    )
}
