use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

/// A 3/3 white Bird creature token with flying and "Whenever this token
/// attacks, target attacking creature gains flying until end of turn."
pub fn token() -> CardDefinition {
    creature("Bird", &[Color::White], &["Bird"], 3, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached_self()),
                vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                Effect::gain_keyword(Objects::Target(0), Flying),
            )
            .with_text("Whenever this creature attacks, target attacking creature gains flying until end of turn."),
        )
}
