use crate::helpers::*;
use crate::ids::RUSH_THE_ROOM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rush the Room: Target creature gets +1/+0 and gains first strike until end of turn. If it's a Goblin or Orc, it also gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUSH_THE_ROOM, "Rush the Room", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            pump_and_grant(0, 1, 0, Keyword::FirstStrike),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().subtype("Goblin").subtype("Orc"),
                },
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ),
        ]),
    )
}
