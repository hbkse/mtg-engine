use crate::ids::MASTER_THIEF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Master Thief: When this creature enters, gain control of target artifact for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_THIEF,
        "Master Thief",
        "{2}{U}{U}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            // Rule 611.2b: the duration ends when you lose control of it.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::YouControlSource,
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    // `ForAsLongAs` replaces the "until end of turn"
                    // duration with its own.
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("When this creature enters, gain control of target artifact for as long as you control this creature."),
    )
}
