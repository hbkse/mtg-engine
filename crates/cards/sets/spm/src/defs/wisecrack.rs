use crate::helpers::*;
use crate::ids::WISECRACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wisecrack: Target creature deals damage equal to its power to itself. If that creature is attacking, Wisecrack deals 2 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WISECRACK, "Wisecrack", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            deals_its(0, 0, Quantity::Power),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().attacking(),
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Fixed(2),
                },
            ),
        ]),
    )
}
