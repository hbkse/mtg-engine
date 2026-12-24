use crate::ids::NO_MERCY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// No Mercy: Whenever a creature deals damage to you, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NO_MERCY, "No Mercy", "{2}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::creature(),
                None,
                DamageRecipient::Player(Who::You),
            ),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("Whenever a creature deals damage to you, destroy it."),
    )
}
