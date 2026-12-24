use crate::ids::ATRIS_ORACLE_OF_HALF_TRUTHS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Atris, Oracle of Half-Truths: Menace
// When Atris enters, target opponent looks at the top three cards of your library and separates them into a face-down pile and a face-up pile. Put one pile into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATRIS_ORACLE_OF_HALF_TRUTHS,
        "Atris, Oracle of Half-Truths",
        "{2}{U}{B}",
        &["Human", "Advisor"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::ChosenBy {
                chooser: PlayerRef::Target(0),
                effect: Box::new(Effect::separate_piles(CardSource::TopOfLibrary(3), PlayerRef::Controller, CardDestination::Hand, CardDestination::Graveyard).face_down_pile()),
            },
        )
        .with_text("When Atris enters, target opponent looks at the top three cards of your library and separates them into a face-down pile and a face-up pile. Put one pile into your hand and the other into your graveyard."),
    )
}
