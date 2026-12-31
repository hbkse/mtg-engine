use crate::helpers::*;
use crate::ids::ARLINN_THE_PACKS_HOPE_ARLINN_THE_MOONS_FURY;
use crate::token_ids;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Arlinn, the Pack's Hope: Daybound
// +1: Until your next turn, you may cast creature spells as though they had flash, and each creature you control enters with an additional +1/+1 counter on it.
// −3: Create two 2/2 green Wolf creature tokens.
// // Arlinn, the Moon's Fury: Nightbound
// +2: Add {R}{G}.
// 0: Until end of turn, Arlinn becomes a 5/5 Werewolf creature with trample, indestructible, and haste.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ARLINN_THE_PACKS_HOPE_ARLINN_THE_MOONS_FURY,
        "Arlinn, the Pack's Hope",
        "{2}{R}{G}",
        "Arlinn",
        4,
    )
    .legendary()
    .with_ability(Ability::daybound())
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::UntilYourNextTurn(Box::new(Effect::GrantPlayerAbilities {
                about: None,
                player: PlayerRef::Controller,
                abilities: vec![
                    Ability::Static(StaticAbility::CastAsThoughFlash {
                        spells: ObjectFilter::spell().with_type(CardType::Creature),
                    }),
                    Ability::Static(StaticAbility::EntersWithCounters {
                        filter: creatures_you_control(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                        condition: None,
                    }),
                ],
            })),
        )
        .with_text("+1: Until your next turn, you may cast creature spells as though they had flash, and each creature you control enters with an additional +1/+1 counter on it."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::create_tokens(token("mid", token_ids::WOLF_2_2_GREEN), 2),
        )
        .with_text("−3: Create two 2/2 green Wolf creature tokens."),
    )
    .with_back_face(
        CardDefinition::planeswalker(
            ARLINN_THE_PACKS_HOPE_ARLINN_THE_MOONS_FURY,
            "Arlinn, the Moon's Fury",
            "",
            "Arlinn",
            4,
        )
        .legendary()
        .with_color_indicator(&[Color::Red, Color::Green])
        .with_ability(Ability::nightbound())
        .with_ability(
            Ability::loyalty(
                2,
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Red, ManaType::Green])),
            )
            .with_text("+2: Add {R}{G}."),
        )
        .with_ability(
            Ability::loyalty(
                0,
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        // Rule 205.1a: a creature, no longer a planeswalker.
                        set_types: Some(vec![CardType::Creature]),
                        set_subtypes: Some(vec!["Werewolf".into()]),
                        set_base_pt: Some((5, 5)),
                        add_abilities: vec![
                            Ability::Keyword(Keyword::Trample),
                            Ability::Keyword(Keyword::Indestructible),
                            Ability::Keyword(Keyword::Haste),
                        ],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("0: Until end of turn, Arlinn becomes a 5/5 Werewolf creature with trample, indestructible, and haste."),
        ),
    )
}
