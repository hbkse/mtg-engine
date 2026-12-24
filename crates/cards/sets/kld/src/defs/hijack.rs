use crate::helpers::*;
use crate::ids::HIJACK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hijack: Gain control of target artifact or creature until end of turn. Untap it. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HIJACK, "Hijack", "{1}{R}{R}").spell(
        vec![TargetSpec::object(artifact_or_creature())],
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
}
