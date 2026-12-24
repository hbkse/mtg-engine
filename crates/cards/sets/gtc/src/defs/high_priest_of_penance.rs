use crate::helpers::*;
use crate::ids::HIGH_PRIEST_OF_PENANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// High Priest of Penance: Whenever this creature is dealt damage, you may destroy target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGH_PRIEST_OF_PENANCE,
        "High Priest of Penance",
        "{W}{B}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![TargetSpec::object(nonland_permanent())],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text(
            "Whenever this creature is dealt damage, you may destroy target nonland permanent.",
        ),
    )
}
