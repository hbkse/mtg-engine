use crate::helpers::*;
use crate::ids::DENNICK_PIOUS_APPRENTICE_DENNICK_PIOUS_APPARITION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dennick, Pious Apprentice: Lifelink
// Cards in graveyards can't be the targets of spells or abilities.
// Disturb {2}{W}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Dennick, Pious Apparition: Flying
// Whenever one or more creature cards are put into graveyards from anywhere, investigate. This ability triggers only once each turn.
// If Dennick would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DENNICK_PIOUS_APPRENTICE_DENNICK_PIOUS_APPARITION,
        "Dennick, Pious Apprentice",
        "{W}{U}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::card_in_graveyard(),
        spells: Some(ObjectFilter::spell()),
        abilities: Some(ObjectFilter::in_zone(FilterZone::Any)),
    }))
    .with_ability(Ability::disturb("{2}{W}{U}"))
    .with_back_face(
        CardDefinition::creature(
            DENNICK_PIOUS_APPRENTICE_DENNICK_PIOUS_APPARITION,
            "Dennick, Pious Apparition",
            "",
            &["Spirit", "Soldier"],
            3,
            2,
        )
        .with_color_indicator(&[Color::White, Color::Blue])
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Graveyard)
                        .object(ObjectFilter::in_zone(FilterZone::Any).represented_by_card().with_type(CardType::Creature)),
                ),
                vec![],
                Effect::investigate(),
            )
            .with_text("Whenever one or more creature cards are put into graveyards from anywhere, investigate. This ability triggers only once each turn."),
        )
        .with_ability(exile_instead_of_graveyard()),
    )
}
