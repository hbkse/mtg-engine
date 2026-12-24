use crate::helpers::*;
use crate::ids::TENTATIVE_CONNECTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tentative Connection: This spell costs {3} less to cast if you control a creature with menace.
// Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TENTATIVE_CONNECTION, "Tentative Connection", "{3}{R}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(you_control_one(
                creatures_you_control().with_keyword(Keyword::Menace),
            )),
        })
        .spell(
            vec![TargetSpec::creature()],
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
