use crate::ids::TWINBLADE_GEIST_TWINBLADE_INVOCATION;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Twinblade Geist: Double strike
// Disturb {2}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Twinblade Invocation: Enchant creature
// Enchanted creature has double strike.
// If Twinblade Invocation would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWINBLADE_GEIST_TWINBLADE_INVOCATION,
        "Twinblade Geist",
        "{1}{W}",
        &["Spirit", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::disturb("{2}{W}"))
    .with_back_face(
        CardDefinition::aura(
            TWINBLADE_GEIST_TWINBLADE_INVOCATION,
            "Twinblade Invocation",
            "",
            ObjectFilter::creature(),
        )
        .with_color_indicator(&[Color::White])
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::DoubleStrike,
        ))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::Exile,
        })),
    )
}
