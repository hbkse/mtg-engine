use crate::helpers::creatures_you_control;
use crate::ids::OHRAN_FROSTFANG;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;

// Ohran Frostfang: Attacking creatures you control have deathtouch.
// Whenever a creature you control deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OHRAN_FROSTFANG,
        "Ohran Frostfang",
        "{3}{G}{G}",
        &["Snake"],
        2,
        6,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(Ability::grant(
        creatures_you_control().attacking(),
        Keyword::Deathtouch,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control deals combat damage to a player, draw a card."),
    )
}
