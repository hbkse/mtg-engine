use crate::ids::PERILOUS_MYR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Perilous Myr: When this creature dies, it deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PERILOUS_MYR,
        "Perilous Myr",
        "{2}",
        &["Phyrexian", "Myr"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("When this creature dies, it deals 2 damage to any target."),
    )
}
