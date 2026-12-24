use crate::ids::KEDEREKT_LEVIATHAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kederekt Leviathan: When this creature enters, return all other nonland permanents to their owners' hands.
// Unearth {6}{U} ({6}{U}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEDEREKT_LEVIATHAN,
        "Kederekt Leviathan",
        "{6}{U}{U}",
        &["Leviathan"],
        5,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::permanent()
                .not_type(CardType::Land)
                .other(),
        )))
        .with_text("When this creature enters, return all other nonland permanents to their owners' hands."),
    )
    .with_ability(Ability::unearth("{6}{U}"))
}
