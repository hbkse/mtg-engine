use crate::helpers::*;
use crate::ids::ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::mechanics::craft;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Altar of the Wretched: When this artifact enters, you may sacrifice a nontoken creature. If you do, draw X cards, then mill X cards, where X is that creature's power.
// Craft with one or more creatures {2}{B}{B}
// {2}{B}: Return this card from your graveyard to your hand.
// // Wretched Bonemass: Wretched Bonemass's power and toughness are each equal to the total power of the exiled cards used to craft it.
// This creature has flying as long as an exiled card used to craft it has flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, protection, reach, trample, and vigilance.
pub fn card() -> CardDefinition {
    // Rule 702.167c.
    let total_power = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::used_to_craft_it()),
        what: Aggregate::TotalPower,
    };
    let bonemass = CardDefinition::creature(
        ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS,
        "Wretched Bonemass",
        "",
        &["Skeleton", "Horror"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_color_indicator(&[Color::Black])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: total_power(),
            toughness: total_power(),
        },
    ))
    // Rules 613.1f / 702.11d: a hexproof variant ("hexproof from black") is
    // gained as it is.
    .with_ability(Ability::Static(StaticAbility::has_keyword_abilities_of(
        ObjectFilter::used_to_craft_it(),
        &[
            Keyword::Flying,
            Keyword::FirstStrike,
            Keyword::DoubleStrike,
            Keyword::Deathtouch,
            Keyword::Haste,
            Keyword::Hexproof,
            Keyword::Indestructible,
            Keyword::Lifelink,
            Keyword::Menace,
            Keyword::Reach,
            Keyword::Trample,
            Keyword::Vigilance,
        ],
    )))
    // Rules 613.1f / 702.16: each protection ability of those cards.
    .with_ability(Ability::Static(StaticAbility::has_protection_abilities_of(
        ObjectFilter::used_to_craft_it(),
    )));
    CardDefinition::artifact(
        ALTAR_OF_THE_WRETCHED_WRETCHED_BONEMASS,
        "Altar of the Wretched",
        "{2}{B}",
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creatures_you_control().token(false),
            },
            then: Some(Box::new(Effect::seq(vec![
                // Rule 608.2h: its power as it last existed.
                Effect::SetX(Amount::Quantity {
                    of: Objects::named("paid"),
                    what: Quantity::Power,
                }),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::X,
                },
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::X,
                },
            ]))),
            otherwise: None,
        })
        .with_text("When this artifact enters, you may sacrifice a nontoken creature. If you do, draw X cards, then mill X cards, where X is that creature's power."),
    )
    .with_ability(Ability::craft(
        "one or more creatures",
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
        craft::at_least(1),
        "{2}{B}{B}",
    ))
    .with_ability(graveyard_ability(
        vec![mana("{2}{B}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}{B}: Return this card from your graveyard to your hand.",
    ))
    .with_back_face(bonemass)
}
