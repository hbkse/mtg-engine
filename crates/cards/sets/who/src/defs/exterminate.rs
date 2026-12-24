use crate::helpers::*;
use crate::ids::EXTERMINATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Exterminate!: Replicate—Tap an untapped Dalek you control. (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
// Destroy target creature. Its controller loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXTERMINATE, "Exterminate!", "{2}{B}")
        .with_ability(Ability::replicate_with(vec![Cost::tap_matching(
            ObjectFilter::permanent().subtype("Dalek").you_control(),
            1,
        )]))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                lose(3, PlayerRef::ControllerOfTarget(0)),
            ]),
        )
}
