use crate::helpers::*;
use crate::ids::ANA_DISCIPLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ana Disciple: {U}, {T}: Target creature gains flying until end of turn.
// {B}, {T}: Target creature gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANA_DISCIPLE,
        "Ana Disciple",
        "{G}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("{U}, {T}: Target creature gains flying until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, 0),
        )
        .with_text("{B}, {T}: Target creature gets -2/-0 until end of turn."),
    )
}
