use crate::ids::GUTTER_SKULKER_GUTTER_SHORTCUT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Gutter Skulker: This creature can't be blocked as long as it's attacking alone.
// Disturb {3}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Gutter Shortcut: Enchant creature
// Enchanted creature can't be blocked as long as it's attacking alone.
// If Gutter Shortcut would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUTTER_SKULKER_GUTTER_SHORTCUT,
        "Gutter Skulker",
        "{3}{U}",
        &["Spirit"],
        3,
        3,
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().attacking_alone(),
        },
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
    .with_ability(Ability::disturb("{3}{U}"))
    .with_back_face(
        CardDefinition::aura(
            GUTTER_SKULKER_GUTTER_SHORTCUT,
            "Gutter Shortcut",
            "",
            ObjectFilter::creature(),
        )
        .with_color_indicator(&[Color::Blue])
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::Attached,
                filter: ObjectFilter::creature().attacking_alone(),
            },
            StaticAbility::Restriction {
                filter: ObjectFilter::attached(),
                restriction: Restriction::CantBeBlocked,
            },
        ))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::Exile,
        })),
    )
}
