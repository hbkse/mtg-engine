use crate::ids::BOND_OF_PASSION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bond of Passion: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. Bond of Passion deals 2 damage to any other target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOND_OF_PASSION, "Bond of Passion", "{4}{R}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::any_target().different_from_target(0),
        ],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            Effect::damage(2, 1),
        ]),
    )
}
