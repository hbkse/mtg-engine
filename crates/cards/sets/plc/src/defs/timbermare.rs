use crate::ids::TIMBERMARE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Timbermare: Haste
// Echo {5}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, tap all other creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIMBERMARE,
        "Timbermare",
        "{3}{G}",
        &["Elemental", "Horse"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::echo("{5}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Tap(Objects::Matching(ObjectFilter::creature().other())),
        )
        .with_text("When this creature enters, tap all other creatures."),
    )
}
