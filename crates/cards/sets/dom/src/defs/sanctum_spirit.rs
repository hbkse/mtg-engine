use crate::ids::SANCTUM_SPIRIT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sanctum Spirit: Lifelink
// Discard a historic card: This creature gains indestructible until end of turn. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANCTUM_SPIRIT,
        "Sanctum Spirit",
        "{3}{W}",
        &["Spirit"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().historic(),
            )],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        )
        .with_text(
            "Discard a historic card: This creature gains indestructible until end of turn.",
        ),
    )
}
