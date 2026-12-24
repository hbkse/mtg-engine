use crate::ids::BURN_AWAY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Burn Away: Burn Away deals 6 damage to target creature. When that creature dies this turn, exile its controller's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURN_AWAY, "Burn Away", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(6, 0),
            // Rule 603.7b: a delayed trigger that lasts this turn.
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOfTarget(0),
                    effect: Box::new(Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                    ))),
                },
            )
            .this_turn(),
        ]),
    )
}
