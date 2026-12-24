use crate::ids::SEARING_BLOOD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Searing Blood: Searing Blood deals 2 damage to target creature. When that creature dies this turn, Searing Blood deals 3 damage to the creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEARING_BLOOD, "Searing Blood", "{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(2, 0),
            // Rule 603.7b: a delayed trigger that lasts this turn.
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Fixed(3),
                },
            )
            .this_turn(),
        ]),
    )
}
