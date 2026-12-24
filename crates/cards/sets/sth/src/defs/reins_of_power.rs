use crate::helpers::*;
use crate::ids::REINS_OF_POWER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reins of Power: Untap all creatures you control and all creatures target opponent controls. You and that opponent each gain control of all creatures the other controls until end of turn. Those creatures gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REINS_OF_POWER, "Reins of Power", "{2}{U}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Untap(Objects::Matching(ObjectFilter::creature().any_of(vec![
                creatures_you_control(),
                ObjectFilter::creature().controlled_by_target(0),
            ]))),
            Effect::call("yours", Objects::Matching(creatures_you_control())),
            Effect::call(
                "theirs",
                Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
            ),
            Effect::GainControl {
                what: Objects::named("theirs"),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::GainControl {
                what: Objects::named("yours"),
                player: PlayerRef::Target(0),
                until_end_of_turn: true,
            },
            Effect::gain_keyword(Objects::named("theirs"), Keyword::Haste),
            Effect::gain_keyword(Objects::named("yours"), Keyword::Haste),
        ]),
    )
}
