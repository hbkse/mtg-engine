use crate::helpers::*;
use crate::ids::WILT_IN_THE_HEAT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wilt in the Heat: This spell costs {2} less to cast if one or more cards left your graveyard this turn.
// Wilt in the Heat deals 5 damage to target creature. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WILT_IN_THE_HEAT, "Wilt in the Heat", "{2}{R}{W}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(card_left_your_graveyard_this_turn()),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::damage(5, 0),
                Effect::exile_instead_of_dying(Objects::Target(0)),
            ]),
        )
}
