use crate::helpers::*;
use crate::ids::SAILORS_BANE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sailors' Bane: This spell costs {1} less to cast for each card you own in exile and in your graveyard that's an instant card, a sorcery card, or a card that has an Adventure.
// Ward {4} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {4}.)
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    // "And/or": a card that's several of these counts once.
    let counted = |zone: ObjectFilter| {
        zone.you_own().any_of(vec![
            any().any_type(&[CardType::Instant, CardType::Sorcery]),
            any().with_adventure(),
        ])
    };
    CardDefinition::creature(
        SAILORS_BANE,
        "Sailors' Bane",
        "{7}{U}{U}",
        &["Dragon", "Turtle"],
        7,
        7,
    )
    .with_ability(Ability::CostsLessBy(count(any().any_of(vec![
        counted(ObjectFilter::card_in_exile()),
        counted(ObjectFilter::card_in_graveyard()),
    ]))))
    .with_ability(Ability::ward("{4}", 0))
}
