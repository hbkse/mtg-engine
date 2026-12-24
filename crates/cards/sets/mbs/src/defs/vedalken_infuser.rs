use crate::helpers::*;
use crate::ids::VEDALKEN_INFUSER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vedalken Infuser: At the beginning of your upkeep, you may put a charge counter on target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_INFUSER,
        "Vedalken Infuser",
        "{3}{U}",
        &["Vedalken", "Wizard"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Optional {
                effect: Box::new(put_counters(Objects::Target(0), named("charge"), 1)),
            },
        )
        .with_text(
            "At the beginning of your upkeep, you may put a charge counter on target artifact.",
        ),
    )
}
