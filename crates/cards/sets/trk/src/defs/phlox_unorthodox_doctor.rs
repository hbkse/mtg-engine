use crate::helpers::*;
use crate::ids::PHLOX_UNORTHODOX_DOCTOR;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Phlox, Unorthodox Doctor: Trample
// Whenever a creature you control with a counter on it deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHLOX_UNORTHODOX_DOCTOR,
        "Phlox, Unorthodox Doctor",
        "{2}{G}{W}",
        &["Denobulan", "Doctor"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().with_any_counter(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control with a counter on it deals combat damage to a player, draw a card."),
    )
}
