use crate::ids::HERALD_OF_THE_FAIR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Herald of the Fair: When this creature enters, target creature you control gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_THE_FAIR,
        "Herald of the Fair",
        "{2}{W}",
        &["Human"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            Effect::pump(0, 1, 1),
        )
        .with_text(
            "When this creature enters, target creature you control gets +1/+1 until end of turn.",
        ),
    )
}
