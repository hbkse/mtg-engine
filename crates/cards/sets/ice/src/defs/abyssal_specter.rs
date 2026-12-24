use crate::helpers::*;
use crate::ids::ABYSSAL_SPECTER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Abyssal Specter: Flying
// Whenever this creature deals damage to a player, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABYSSAL_SPECTER,
        "Abyssal Specter",
        "{2}{B}{B}",
        &["Specter"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            discard_for(1, PlayerRef::Triggering),
        )
        .with_text("Whenever this creature deals damage to a player, that player discards a card."),
    )
}
