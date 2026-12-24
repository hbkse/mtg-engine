use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A 1/1 black Assassin creature token with deathtouch and "Whenever this
/// creature deals damage to a planeswalker, destroy that planeswalker."
pub fn token() -> CardDefinition {
    creature("Assassin", &[Color::Black], &["Assassin"], 1, 1)
        .with_keywords(&[Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(ObjectFilter::attached_self())
                        .object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
                ),
                vec![],
                Effect::Destroy(Objects::Triggering),
            )
            .with_text(
                "Whenever this creature deals damage to a planeswalker, destroy that planeswalker.",
            ),
        )
}
