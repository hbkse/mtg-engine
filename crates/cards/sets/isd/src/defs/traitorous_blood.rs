use crate::ids::TRAITOROUS_BLOOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Traitorous Blood: Gain control of target creature until end of turn. Untap it. It gains trample and haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRAITOROUS_BLOOD, "Traitorous Blood", "{1}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        ]),
    )
}
