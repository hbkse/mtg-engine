use crate::helpers::*;
use crate::ids::RECLUSIVE_ARTIFICER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Reclusive Artificer: Haste (This creature can attack and {T} as soon as it comes under your control.)
// When this creature enters, you may have it deal damage to target creature equal to the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECLUSIVE_ARTIFICER,
        "Reclusive Artificer",
        "{2}{U}{R}",
        &["Human", "Artificer"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: artifacts_you_control(),
                }),
            },
        )
        .with_text("When this creature enters, you may have it deal damage to target creature equal to the number of artifacts you control."),
    )
}
