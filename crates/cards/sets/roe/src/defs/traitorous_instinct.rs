use crate::ids::TRAITOROUS_INSTINCT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Traitorous Instinct: Gain control of target creature until end of turn. Untap that creature. Until end of turn, it gets +2/+0 and gains haste.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRAITOROUS_INSTINCT, "Traitorous Instinct", "{3}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::pump(0, 2, 0),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        ]),
    )
}
