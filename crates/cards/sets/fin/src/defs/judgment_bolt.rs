use crate::helpers::*;
use crate::ids::JUDGMENT_BOLT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Judgment Bolt: Judgment Bolt deals 5 damage to target creature and X damage to that creature's controller, where X is the number of Equipment you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JUDGMENT_BOLT, "Judgment Bolt", "{3}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(5)),
                (
                    DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    count(ObjectFilter::permanent().subtype("Equipment").you_control()),
                ),
            ],
        )]),
    )
}
