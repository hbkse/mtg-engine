use crate::ids::FACELESS_DEVOURER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Faceless Devourer: Shadow (This creature can block or be blocked by only creatures with shadow.)
// When this creature enters, exile another target creature with shadow.
// When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FACELESS_DEVOURER,
        "Faceless Devourer",
        "{2}{B}",
        &["Nightmare", "Horror"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().other().with_keyword(Keyword::Shadow),
            )],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("When this creature enters, exile another target creature with shadow."),
    )
    // Rule 607.2a: linked to the ability above.
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::ExiledWithThis,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control."),
    )
}
