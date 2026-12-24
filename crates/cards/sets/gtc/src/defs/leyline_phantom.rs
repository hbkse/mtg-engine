use crate::ids::LEYLINE_PHANTOM;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Leyline Phantom: When this creature deals combat damage, return it to its owner's hand. (Return it only if it survived combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEYLINE_PHANTOM,
        "Leyline Phantom",
        "{4}{U}",
        &["Illusion"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Anything,
            ),
            vec![],
            // Only if it's still on the battlefield (it survived combat).
            Effect::ReturnToHand(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text("When this creature deals combat damage, return it to its owner's hand. (Return it only if it survived combat.)"),
    )
}
