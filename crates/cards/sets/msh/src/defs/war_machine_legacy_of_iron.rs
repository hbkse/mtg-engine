use crate::ids::WAR_MACHINE_LEGACY_OF_IRON;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// War Machine, Legacy of Iron: Flying
// At the beginning of combat on your turn, another target creature you control gets +X/+0 until end of turn, where X is War Machine's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAR_MACHINE_LEGACY_OF_IRON,
        "War Machine, Legacy of Iron",
        "{2}{R/W}",
        &["Human", "Hero"],
        1,
        3,
    )
    .also_type(Artifact)
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control().other()],
            // X is his power as the ability resolves (rule 608.2h).
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::at_least_zero(Amount::Quantity { of: Objects::This, what: Quantity::Power }),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("At the beginning of combat on your turn, another target creature you control gets +X/+0 until end of turn, where X is War Machine's power."),
    )
}
