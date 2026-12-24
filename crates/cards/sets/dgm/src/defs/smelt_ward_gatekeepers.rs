use crate::helpers::*;
use crate::ids::SMELT_WARD_GATEKEEPERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Smelt-Ward Gatekeepers: When this creature enters, if you control two or more Gates, gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMELT_WARD_GATEKEEPERS,
        "Smelt-Ward Gatekeepers",
        "{3}{R}",
        &["Human", "Warrior"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(ObjectFilter::permanent().subtype("Gate"), 2),
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
        .with_text("When this creature enters, if you control two or more Gates, gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn."),
    )
}
