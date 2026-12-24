use crate::ids::THE_WASP_WINSOME_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// The Wasp, Winsome Avenger: Flash
// Flying
// When The Wasp enters, target Hero gains hexproof until end of turn.
// Whenever The Wasp attacks, tap target creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_WASP_WINSOME_AVENGER,
        "The Wasp, Winsome Avenger",
        "{1}{U}",
        &["Human", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // "Target Hero": any permanent of that subtype, herself included.
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Hero"),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
        )
        .with_text("When The Wasp enters, target Hero gains hexproof until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever The Wasp attacks, tap target creature defending player controls."),
    )
}
