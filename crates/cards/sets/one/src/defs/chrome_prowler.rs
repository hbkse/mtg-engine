use crate::helpers::*;
use crate::ids::CHROME_PROWLER;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Chrome Prowler: Flash
// When this creature enters, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHROME_PROWLER,
        "Chrome Prowler",
        "{2}{U}",
        &["Phyrexian", "Cat"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("When this creature enters, tap target creature an opponent controls."),
    )
}
