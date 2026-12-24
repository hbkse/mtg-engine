use crate::ids::JACES_DEFEAT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Jace's Defeat: Counter target blue spell. If it was a Jace planeswalker spell, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JACES_DEFEAT, "Jace's Defeat", "{1}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().color(Color::Blue))],
        Effect::seq(vec![
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::spell()
                        .with_type(CardType::Planeswalker)
                        .subtype("Jace"),
                },
                Effect::scry(2),
            ),
            Effect::counter(0),
        ]),
    )
}
