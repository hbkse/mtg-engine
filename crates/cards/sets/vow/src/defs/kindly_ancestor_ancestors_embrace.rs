use crate::ids::KINDLY_ANCESTOR_ANCESTORS_EMBRACE;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Kindly Ancestor: Lifelink
// Disturb {1}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Ancestor's Embrace: Enchant creature
// Enchanted creature has lifelink.
// If Ancestor's Embrace would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINDLY_ANCESTOR_ANCESTORS_EMBRACE,
        "Kindly Ancestor",
        "{2}{W}",
        &["Spirit"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::disturb("{1}{W}"))
    .with_back_face(
        CardDefinition::aura(
            KINDLY_ANCESTOR_ANCESTORS_EMBRACE,
            "Ancestor's Embrace",
            "",
            ObjectFilter::creature(),
        )
        .with_color_indicator(&[Color::White])
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
        // Rule 614.1a: from anywhere, the stack included.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::Exile,
        })),
    )
}
