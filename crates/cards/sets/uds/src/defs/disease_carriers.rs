use crate::ids::DISEASE_CARRIERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Disease Carriers: When this creature dies, target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISEASE_CARRIERS,
        "Disease Carriers",
        "{2}{B}{B}",
        &["Rat"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature()],
            Effect::pump(Objects::Target(0), -2, -2),
        )
        .with_text("When this creature dies, target creature gets -2/-2 until end of turn."),
    )
}
