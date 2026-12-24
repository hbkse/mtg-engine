use crate::ids::VISARA_THE_DREADFUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Visara the Dreadful: Flying
// {T}: Destroy target creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VISARA_THE_DREADFUL,
        "Visara the Dreadful",
        "{3}{B}{B}{B}",
        &["Gorgon"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .with_text("{T}: Destroy target creature. It can't be regenerated."),
    )
}
