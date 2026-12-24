use crate::ids::SKYSTREAMER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Skystreamer: Assist (Another player can pay up to {4} of this spell's cost.)
// Flying
// When this creature enters, target player gains 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYSTREAMER, "Skystreamer", "{4}{W}", &["Griffin"], 3, 2)
        .with_ability(Ability::assist())
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::GainLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(4),
                },
            )
            .with_text("When this creature enters, target player gains 4 life."),
        )
}
