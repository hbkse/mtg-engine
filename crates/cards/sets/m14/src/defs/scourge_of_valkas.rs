use crate::helpers::*;
use crate::ids::SCOURGE_OF_VALKAS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scourge of Valkas: Flying
// Whenever this creature or another Dragon you control enters, it deals X damage to any target, where X is the number of Dragons you control.
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    let dragons = || ObjectFilter::permanent().subtype("Dragon").you_control();
    CardDefinition::creature(
        SCOURGE_OF_VALKAS,
        "Scourge of Valkas",
        "{2}{R}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent().any_of(vec![ObjectFilter::attached_self(), dragons()]),
            ),
            vec![TargetSpec::any_target()],
            // Rule 608.2h: X is counted as the ability resolves.
            Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::Target(0),
                amount: count(dragons()),
            },
        )
        .with_text("Whenever this creature or another Dragon you control enters, it deals X damage to any target, where X is the number of Dragons you control."),
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
