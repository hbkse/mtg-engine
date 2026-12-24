use crate::ids::THRULL_CHAMPION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thrull Champion: Thrull creatures get +1/+1.
// {T}: Gain control of target Thrull for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRULL_CHAMPION,
        "Thrull Champion",
        "{4}{B}",
        &["Thrull"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature().subtype("Thrull"),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Thrull"),
            )],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::YouControlSource,
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("{T}: Gain control of target Thrull for as long as you control this creature."),
    )
}
