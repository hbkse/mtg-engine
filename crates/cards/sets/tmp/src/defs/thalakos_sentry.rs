use crate::ids::THALAKOS_SENTRY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Thalakos Sentry: Shadow (This creature can block or be blocked by only creatures with shadow.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALAKOS_SENTRY,
        "Thalakos Sentry",
        "{1}{U}",
        &["Thalakos", "Soldier"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Shadow])
}
