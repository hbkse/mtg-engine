use crate::helpers::*;
use crate::ids::REPTILIAN_RECRUITER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reptilian Recruiter: Trample
// When this creature enters, choose target creature. If that creature's power is 2 or less or if you control another Lizard, gain control of that creature until end of turn, untap it, and it gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REPTILIAN_RECRUITER,
        "Reptilian Recruiter",
        "{3}{R}{R}",
        &["Lizard", "Warrior"],
        4,
        2,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::when(
                Condition::Any(vec![
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().max_power(2),
                    },
                    you_control_one(ObjectFilter::permanent().subtype("Lizard").you_control().other()),
                ]),
                Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::Target(0)),
                    Effect::gain_keyword(Objects::Target(0), Haste),
                ]),
            ),
        )
        .with_text("When this creature enters, choose target creature. If that creature's power is 2 or less or if you control another Lizard, gain control of that creature until end of turn, untap it, and it gains haste until end of turn."),
    )
}
