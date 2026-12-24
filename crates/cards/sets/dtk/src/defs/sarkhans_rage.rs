use crate::helpers::*;
use crate::ids::SARKHANS_RAGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sarkhan's Rage: Sarkhan's Rage deals 5 damage to any target. If you control no Dragons, Sarkhan's Rage deals 2 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SARKHANS_RAGE, "Sarkhan's Rage", "{4}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(5, 0),
            Effect::when(
                Condition::Not(Box::new(you_control_one(
                    ObjectFilter::permanent().subtype("Dragon"),
                ))),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(2),
                },
            ),
        ]),
    )
}
