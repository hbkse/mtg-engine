use crate::helpers::*;
use crate::ids::KICK_IN_THE_DOOR;
use mtg_engine_core::ability::{Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kick in the Door: Put a +1/+1 counter on target creature. That creature gains haste until end of turn and can't be blocked by Walls this turn. Venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KICK_IN_THE_DOOR, "Kick in the Door", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            plus_one_counter(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            Effect::restrict(
                Objects::Target(0),
                Restriction::CantBeBlockedBy(ObjectFilter::permanent().subtype("Wall")),
            ),
            Effect::venture(),
        ]),
    )
}
