use crate::ids::WINDRIDER_PATROL;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Windrider Patrol: Flying
// Whenever this creature deals combat damage to a player, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINDRIDER_PATROL,
        "Windrider Patrol",
        "{3}{U}{U}",
        &["Merfolk", "Wizard"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::scry(2),
        )
        .with_text("Whenever this creature deals combat damage to a player, scry 2."),
    )
}
