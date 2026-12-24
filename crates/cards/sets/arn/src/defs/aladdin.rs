use crate::helpers::*;
use crate::ids::ALADDIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aladdin: {1}{R}{R}, {T}: Gain control of target artifact for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALADDIN, "Aladdin", "{2}{R}{R}", &["Human", "Rogue"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}{R}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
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
            .with_text("{1}{R}{R}, {T}: Gain control of target artifact for as long as you control this creature."),
        )
}
