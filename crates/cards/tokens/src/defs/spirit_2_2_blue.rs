use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

/// A 2/2 blue Spirit creature token with vigilance and "Whenever you draw a
/// card, put a +1/+1 counter on this creature."
pub fn token() -> CardDefinition {
    creature("Spirit", &[Color::Blue], &["Spirit"], 2, 2)
        .with_keywords(&[Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, None),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever you draw a card, put a +1/+1 counter on this creature."),
        )
}
