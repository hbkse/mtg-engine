use crate::helpers::*;
use crate::ids::OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, CharacteristicChanges, Effect, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Oko, Lorwyn Liege: At the beginning of your first main phase, you may pay {G}. If you do, transform Oko.
// +2: Up to one target creature gains all creature types. (This effect doesn't end.)
// +1: Target creature gets -2/-0 until your next turn.
// // Oko, Shadowmoor Scion: At the beginning of your first main phase, you may pay {U}. If you do, transform Oko.
// −1: Mill three cards. You may put a permanent card from among them into your hand.
// −3: Create two 3/3 green Elk creature tokens.
// −6: Choose a creature type. You get an emblem with "Creatures you control of the chosen type get +3/+3 and have vigilance and hexproof."
pub fn card() -> CardDefinition {
    let chosen = || creatures_you_control().chosen_type();
    CardDefinition::planeswalker(
        OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION,
        "Oko, Lorwyn Liege",
        "{2}{U}",
        "Oko",
        3,
    )
    .legendary()
    .with_ability(first_main_phase_transform(
        "{G}",
        "At the beginning of your first main phase, you may pay {G}. If you do, transform Oko.",
    ))
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::creature().optional()],
            // Rule 611.2a: no duration, so it lasts indefinitely.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    all_creature_types: true,
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("+2: Up to one target creature gains all creature types."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature()],
            Effect::UntilYourNextTurn(Box::new(Effect::pump(0, -2, 0))),
        )
        .with_text("+1: Target creature gets -2/-0 until your next turn."),
    )
    .with_back_face(
        CardDefinition::planeswalker(
            OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION,
            "Oko, Shadowmoor Scion",
            "",
            "Oko",
            3,
        )
        .legendary()
        .with_color_indicator(&[Color::Green])
        .with_ability(first_main_phase_transform(
            "{U}",
            "At the beginning of your first main phase, you may pay {U}. If you do, transform Oko.",
        ))
        .with_ability(
            Ability::loyalty(
                -1,
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(3),
                    }.named("milled"),
                    Effect::ChooseCards {
                        together: vec![],
                        chooser: PlayerRef::Controller,
                        from: CardSource::Those(Objects::named("milled")),
                        filter: permanent_card(FilterZone::Any),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                    },
                ]),
            )
            .with_text("−1: Mill three cards. You may put a permanent card from among them into your hand."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::create_tokens(token("ecl", token_ids::ELK), 2),
            )
            .with_text("−3: Create two 3/3 green Elk creature tokens."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCreatureType,
                    Effect::CreateEmblem {
                        player: mtg_engine_core::effect::PlayerRef::Controller,
                        abilities: vec![
                            Ability::anthem(chosen(), 3, 3),
                            Ability::grant(chosen(), Vigilance),
                            Ability::grant(chosen(), Hexproof),
                        ],
                    },
                ]),
            )
            .with_text("−6: Choose a creature type. You get an emblem with \"Creatures you control of the chosen type get +3/+3 and have vigilance and hexproof.\""),
        ),
    )
}
