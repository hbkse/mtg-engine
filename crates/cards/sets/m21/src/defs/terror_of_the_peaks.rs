use crate::helpers::*;
use crate::ids::TERROR_OF_THE_PEAKS;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Terror of the Peaks: Flying. Spells your opponents cast that target this
// creature cost an additional 3 life to cast. Whenever another creature you
// control enters, this creature deals damage equal to that creature's power
// to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERROR_OF_THE_PEAKS,
        "Terror of the Peaks",
        "{3}{R}{R}",
        &["Dragon"],
        5,
        4,
    )
    .with_keywords(&[Flying])
    // Rules 601.2f / 118.8.
    .with_ability(Ability::Static(StaticAbility::TargetingThisCostsLife {
        casters: Who::Opponent,
        life: 3,
    }))
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever another creature you control enters, this creature deals damage equal to that creature's power to any target."),
    )
}
