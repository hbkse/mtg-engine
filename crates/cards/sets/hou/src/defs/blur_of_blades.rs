use crate::helpers::*;
use crate::ids::BLUR_OF_BLADES;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Blur of Blades: Put a -1/-1 counter on target creature. Blur of Blades deals 2 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLUR_OF_BLADES, "Blur of Blades", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
