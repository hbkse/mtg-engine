use crate::ids::ZENITH_SEEKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Zenith Seeker: Flying
// Whenever you cycle or discard a card, target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZENITH_SEEKER,
        "Zenith Seeker",
        "{3}{U}",
        &["Bird", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text(
            "Whenever you cycle or discard a card, target creature gains flying until end of turn.",
        ),
    )
}
