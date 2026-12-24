use crate::helpers::put_counters;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

/// A 2/2 black and green Wolf creature token with "When this creature dies,
/// put a loyalty counter on each Garruk you control."
pub fn token() -> CardDefinition {
    creature("Wolf", &[Color::Black, Color::Green], &["Wolf"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            put_counters(
                Objects::Matching(ObjectFilter::permanent().you_control().subtype("Garruk")),
                CounterKind::Loyalty,
                1,
            ),
        )
        .with_text("When this creature dies, put a loyalty counter on each Garruk you control."),
    )
}
