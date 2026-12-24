use crate::ids::TRAILBLAZING_HISTORIAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Trailblazing Historian: Haste
// {T}: Another target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRAILBLAZING_HISTORIAN,
        "Trailblazing Historian",
        "{1}{R}",
        &["Human", "Shaman"],
        1,
        3,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature().other()],
            Effect::gain_keyword(Objects::Target(0), Haste),
        )
        .with_text("{T}: Another target creature gains haste until end of turn."),
    )
}
