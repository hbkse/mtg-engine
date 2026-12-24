use crate::helpers::*;
use crate::ids::CROWN_OF_EMPIRES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crown of Empires: {3}, {T}: Tap target creature. Gain control of that creature instead if you control artifacts named Scepter of Empires and Throne of Empires.
pub fn card() -> CardDefinition {
    let artifact_named = |name| ObjectFilter::permanent().with_type(Artifact).named(name);
    CardDefinition::artifact(CROWN_OF_EMPIRES, "Crown of Empires", "{2}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::creature()],
            // "Instead" of tapping: whether you control both is checked as
            // it resolves (608.2c); control is gained indefinitely.
            Effect::if_else(
                Condition::All(vec![
                    control_at_least(artifact_named("Scepter of Empires"), 1),
                    control_at_least(artifact_named("Throne of Empires"), 1),
                ]),
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
                Effect::Tap(Objects::Target(0)),
            ),
        )
        .with_text("{3}, {T}: Tap target creature. Gain control of that creature instead if you control artifacts named Scepter of Empires and Throne of Empires."),
    )
}
