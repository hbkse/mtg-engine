use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A 5/4 red and green Dragon Spirit creature token with "When this token
/// deals damage, sacrifice it."
pub fn token() -> CardDefinition {
    creature(
        "Dragon Spirit",
        &[Color::Red, Color::Green],
        &["Dragon", "Spirit"],
        5,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Anything,
            ),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When this creature deals damage, sacrifice it."),
    )
}
