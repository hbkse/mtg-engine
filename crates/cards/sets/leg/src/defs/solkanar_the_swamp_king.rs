use crate::ids::SOLKANAR_THE_SWAMP_KING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sol'kanar the Swamp King: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// Whenever a player casts a black spell, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLKANAR_THE_SWAMP_KING,
        "Sol'kanar the Swamp King",
        "{2}{U}{B}{R}",
        &["Demon"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Swampwalk])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::Black)),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever a player casts a black spell, you gain 1 life."),
    )
}
