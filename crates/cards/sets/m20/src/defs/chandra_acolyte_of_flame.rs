use crate::helpers::*;
use crate::ids::CHANDRA_ACOLYTE_OF_FLAME;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chandra, Acolyte of Flame: 0: Put a loyalty counter on each red planeswalker you control.
// 0: Create two 1/1 red Elemental creature tokens. They gain haste. Sacrifice them at the beginning of the next end step.
// −2: You may cast target instant or sorcery card with mana value 3 or less from your graveyard. If that spell would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_ACOLYTE_OF_FLAME,
        "Chandra, Acolyte of Flame",
        "{1}{R}{R}",
        "Chandra",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(planeswalkers_you_control().color(Color::Red)),
                counter: CounterKind::Loyalty,
                count: Amount::Fixed(1),
            },
        )
        .with_text("0: Put a loyalty counter on each red planeswalker you control."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("m20", token_ids::ELEMENTAL_1_1_RED), 2).named("created"),
                // "They gain haste": no duration, so it lasts (611.2a).
                Effect::Continuous {
                    what: Objects::named("created"),
                    kind: mtg_engine_core::state::ContinuousEffectKind::GainAbility(Box::new(
                        Ability::Keyword(Keyword::Haste),
                    )),
                    until_end_of_turn: false,
                },
                // Rule 603.7c: "them" are the tokens this ability created.
                at_next_end_step(Effect::sacrifice(Objects::named("created"))),
            ]),
        )
        .with_text("0: Create two 1/1 red Elemental creature tokens. They gain haste. Sacrifice them at the beginning of the next end step."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .max_mana_value(3),
            )],
            // Rules 608.2g / 614.1a.
            Effect::CastIfAble {
less: 0,
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                free: false,
                optional: true,
                exiled_instead_of_graveyard: true,
                cost: None,
            },
        )
        .with_text("−2: You may cast target instant or sorcery card with mana value 3 or less from your graveyard. If that spell would be put into your graveyard, exile it instead."),
    )
}
