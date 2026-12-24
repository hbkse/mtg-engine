use crate::helpers::*;
use crate::ids::FIRESONG_AND_SUNSPEAKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Firesong and Sunspeaker: Red instant and sorcery spells you control have lifelink.
// Whenever a white instant or sorcery spell causes you to gain life, Firesong and Sunspeaker deals 3 damage to target creature or player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRESONG_AND_SUNSPEAKER,
        "Firesong and Sunspeaker",
        "{4}{R}{W}",
        &["Minotaur", "Cleric"],
        4,
        6,
    )
    .legendary()
    .with_ability(Ability::grant(
        instant_or_sorcery_spell().color(Color::Red).you_control(),
        Keyword::Lifelink,
    ))
    .with_ability(
        Ability::triggered(
            // Rules 119.9 / 120.3f: the spell that caused the gain (its own
            // instruction or its lifelink damage).
            Trigger::On(
                EventFilter::new(EventKind::LifeGained)
                    .by(Who::You)
                    .source(instant_or_sorcery_spell().color(Color::White)),
            ),
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(ObjectFilter::creature()),
                TargetFilter::Player(ControllerFilter::Any),
            ]))],
            Effect::damage(3, 0),
        )
        .with_text("Whenever a white instant or sorcery spell causes you to gain life, Firesong and Sunspeaker deals 3 damage to target creature or player."),
    )
}
