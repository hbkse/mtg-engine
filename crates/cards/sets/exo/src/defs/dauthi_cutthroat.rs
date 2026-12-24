use crate::helpers::*;
use crate::ids::DAUTHI_CUTTHROAT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dauthi Cutthroat: Shadow (This creature can block or be blocked by only creatures with shadow.)
// {1}{B}, {T}: Destroy target creature with shadow.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUTHI_CUTTHROAT,
        "Dauthi Cutthroat",
        "{1}{B}",
        &["Dauthi", "Minion"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Shadow),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}{B}, {T}: Destroy target creature with shadow."),
    )
}
