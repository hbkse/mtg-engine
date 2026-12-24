use crate::helpers::*;
use crate::ids::BURN_THE_ACCURSED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Burn the Accursed: Burn the Accursed deals 5 damage to target creature and 2 damage to that creature's controller. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURN_THE_ACCURSED, "Burn the Accursed", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            exile_instead_of_dying(0),
            // Rules 120.3 / 608.2h: both at once.
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(5)),
                    (
                        DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                        Amount::Fixed(2),
                    ),
                ],
            ),
        ]),
    )
}
