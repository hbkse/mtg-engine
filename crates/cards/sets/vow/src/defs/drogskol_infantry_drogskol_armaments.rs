use crate::ids::DROGSKOL_INFANTRY_DROGSKOL_ARMAMENTS;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Drogskol Infantry: Disturb {3}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Drogskol Armaments: Enchant creature
// Enchanted creature gets +2/+2.
// If Drogskol Armaments would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROGSKOL_INFANTRY_DROGSKOL_ARMAMENTS,
        "Drogskol Infantry",
        "{1}{W}",
        &["Spirit", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::disturb("{3}{W}"))
    .with_back_face(
        CardDefinition::aura(
            DROGSKOL_INFANTRY_DROGSKOL_ARMAMENTS,
            "Drogskol Armaments",
            "",
            ObjectFilter::creature(),
        )
        .with_color_indicator(&[Color::White])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::Exile,
        })),
    )
}
