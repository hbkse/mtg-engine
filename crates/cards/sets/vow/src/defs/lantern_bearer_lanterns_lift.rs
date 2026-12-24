use crate::ids::LANTERN_BEARER_LANTERNS_LIFT;
use mtg_engine_core::ability::{Ability, Instead, Keyword::Flying, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Lantern Bearer: Flying
// Disturb {2}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Lanterns' Lift: Enchant creature
// Enchanted creature gets +1/+1 and has flying.
// If Lanterns' Lift would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LANTERN_BEARER_LANTERNS_LIFT,
        "Lantern Bearer",
        "{U}",
        &["Spirit"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::disturb("{2}{U}"))
    .with_back_face(
        CardDefinition::aura(
            LANTERN_BEARER_LANTERNS_LIFT,
            "Lanterns' Lift",
            "",
            ObjectFilter::creature(),
        )
        .with_color_indicator(&[Color::Blue])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::Exile,
        })),
    )
}
