use crate::ids::SOOT_IMP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Soot Imp: Flying
// Whenever a player casts a nonblack spell, that player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOOT_IMP, "Soot Imp", "{1}{B}{B}", &["Imp"], 1, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, ObjectFilter::spell().not_color(Color::Black)),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Triggering,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a player casts a nonblack spell, that player loses 1 life."),
        )
}
