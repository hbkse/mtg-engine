use crate::ids::THOUGHT_HARVESTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thought Harvester: Devoid (This card has no color.)
// Flying
// Whenever you cast a colorless spell, target opponent exiles the top card of their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THOUGHT_HARVESTER, "Thought Harvester", "{3}{U}", &["Eldrazi", "Drone"], 2, 4)
        .devoid()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().colorless()),
                vec![TargetSpec::opponent()],
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(1)),
                }),
            )
            .with_text("Whenever you cast a colorless spell, target opponent exiles the top card of their library."),
        )
}
