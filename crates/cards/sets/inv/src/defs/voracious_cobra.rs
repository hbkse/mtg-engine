use crate::ids::VORACIOUS_COBRA;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Voracious Cobra: First strike
// Whenever this creature deals combat damage to a creature, destroy that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VORACIOUS_COBRA,
        "Voracious Cobra",
        "{2}{R}{G}",
        &["Snake"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Creature,
            ),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text(
            "Whenever this creature deals combat damage to a creature, destroy that creature.",
        ),
    )
}
