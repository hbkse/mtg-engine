use crate::ids::BREAK_THE_SPELL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Break the Spell: Destroy target enchantment. If a permanent you controlled or a token was destroyed this way, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BREAK_THE_SPELL, "Break the Spell", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                Condition::Happened {
                    // Rule 701.8a: judged as it last existed (608.2h).
                    event: EventFilter::new(EventKind::Destroyed).object(
                        ObjectFilter::permanent().any_of(vec![
                            ObjectFilter::permanent().you_control(),
                            ObjectFilter::permanent().token(true),
                        ]),
                    ),
                    window: Window::ThisResolution,
                },
                Effect::draw(1),
            ),
        ]),
    )
}
