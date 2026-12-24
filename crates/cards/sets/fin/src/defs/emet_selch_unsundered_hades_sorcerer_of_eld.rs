use crate::helpers::*;
use crate::ids::EMET_SELCH_UNSUNDERED_HADES_SORCERER_OF_ELD;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword::*, ProposedEvent, StaticAbility, Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Emet-Selch, Unsundered: Vigilance
// Whenever Emet-Selch enters or attacks, draw a card, then discard a card.
// At the beginning of your upkeep, if there are fourteen or more cards in your graveyard, you may transform Emet-Selch.
// // Hades, Sorcerer of Eld: Vigilance
// Echo of the Lost — During your turn, you may play cards from your graveyard.
// If a card or token would be put into your graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMET_SELCH_UNSUNDERED_HADES_SORCERER_OF_ELD,
        "Emet-Selch, Unsundered",
        "{1}{U}{B}",
        &["Elder", "Wizard"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            loot(),
        )
        .with_text("Whenever Emet-Selch enters or attacks, draw a card, then discard a card."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_graveyard().you_own()),
                n: 14,
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Transform(Objects::This)),
            },
        )
        .with_text("At the beginning of your upkeep, if there are fourteen or more cards in your graveyard, you may transform Emet-Selch."),
    )
    .with_back_face(
        CardDefinition::creature(
            EMET_SELCH_UNSUNDERED_HADES_SORCERER_OF_ELD,
            "Hades, Sorcerer of Eld",
            "",
            &["Avatar"],
            6,
            6,
        )
        .legendary()
        .with_color_indicator(&[Color::Blue, Color::Black])
        .with_keywords(&[Vigilance])
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_graveyard().you_control(),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: Some(Condition::YourTurn),
            additional_costs: vec![],
            life_for_mana_value: false,
        }))
        // Rule 614.1a: "exile it instead" for a card or a token.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).you_own(),
            },
            instead: Instead::Exile,
        })),
    )
}
