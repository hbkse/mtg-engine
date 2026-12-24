use crate::helpers::*;
use crate::ids::ETALI_PRIMAL_CONQUEROR_ETALI_PRIMAL_SICKNESS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Etali, Primal Conqueror: Trample
// When Etali enters, each player exiles cards from the top of their library until they exile a nonland card. You may cast any number of spells from among the nonland cards exiled this way without paying their mana costs.
// {9}{G/P}: Transform Etali. Activate only as a sorcery.
// // Etali, Primal Sickness: Trample, indestructible
// Whenever Etali deals combat damage to a player, they get that many poison counters. (A player with ten or more poison counters loses the game.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETALI_PRIMAL_CONQUEROR_ETALI_PRIMAL_SICKNESS,
        "Etali, Primal Conqueror",
        "{5}{R}{R}",
        &["Elder", "Dinosaur"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        // Rules 701.13a / 608.2g: each player in turn exiles until a
        // nonland card; the spells are cast while this resolves.
        Ability::when_enters(Effect::seq(vec![
            Effect::ExileFromTopUntil {
                player: PlayerRef::EachPlayer,
                until: ExileUntil::Matching(
                    ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                ),
                with_source: false,
            }.named("exiled"),
            Effect::CastAnyNumber {
                what: Objects::Matching(ObjectFilter::card_in_exile().among(Objects::named("exiled"))),
                free: true,
                play_lands: false,
                spells: None,
                max_total_mana_value: None,
                exiled_instead_of_graveyard: false,
                max: None,
            },
        ]))
        .with_text("When Etali enters, each player exiles cards from the top of their library until they exile a nonland card. You may cast any number of spells from among the nonland cards exiled this way without paying their mana costs."),
    )
    .with_ability(transform_ability(
        "{9}{G/P}",
        "{9}{G/P}: Transform Etali. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            ETALI_PRIMAL_CONQUEROR_ETALI_PRIMAL_SICKNESS,
            "Etali, Primal Sickness",
            "",
            &["Phyrexian", "Elder", "Dinosaur"],
            11,
            11,
        )
        .legendary()
        .with_color_indicator(&[Color::Red, Color::Green])
        .with_keywords(&[Trample, Indestructible])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                // Rule 122.1f.
                Effect::poison_counters(PlayerRef::Triggering, Amount::EventAmount),
            )
            .with_text(
                "Whenever Etali deals combat damage to a player, they get that many poison counters.",
            ),
        ),
    )
}
