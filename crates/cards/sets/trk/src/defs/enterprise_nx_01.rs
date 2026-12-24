use crate::helpers::*;
use crate::ids::ENTERPRISE_NX_01;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Enterprise NX-01: When Enterprise NX-01 enters, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
// 6+ | Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ENTERPRISE_NX_01, "Enterprise NX-01", "{3}{U}")
        .legendary()
        .with_subtypes(&["Spacecraft"])
        .with_pt(4, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
                tap_and_stun(Objects::Target(0)),
            )
            .with_text("When Enterprise NX-01 enters, tap target creature an opponent controls and put a stun counter on it."),
        )
        .with_ability(Ability::station())
        .station_symbol(
            6,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::Keyword(Keyword::Vigilance),
            ],
            true,
        )
}
