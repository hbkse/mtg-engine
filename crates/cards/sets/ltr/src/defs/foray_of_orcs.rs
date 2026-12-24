use crate::helpers::*;
use crate::ids::FORAY_OF_ORCS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Foray of Orcs: Amass Orcs 2. When you do, Foray of Orcs deals X damage to target creature an opponent controls, where X is the amassed Army's power. (To amass Orcs 2, put two +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORAY_OF_ORCS, "Foray of Orcs", "{3}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::amass_you("Orc", 2).named("army"),
            // Rules 603.12 / 701.47b: amassing always happens.
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(opponents_creature())],
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::named("army"),
                        what: Quantity::Power,
                    },
                }),
            },
        ]),
    )
}
