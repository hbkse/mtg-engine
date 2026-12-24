use crate::helpers::*;
use crate::ids::{ARGOTH_SANCTUM_OF_NATURE, TITANIA_GAEA_INCARNATE, TITANIA_VOICE_OF_GAEA};
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Titania, Gaea Incarnate (the combined back face of Titania, Voice of
// Gaea and Argoth, Sanctum of Nature, rule 713.1):
// Reach, vigilance, trample, haste
// Titania's power and toughness are each equal to the number of lands you control.
// When Titania enters, return all land cards from your graveyard to the battlefield tapped.
// {3}{G}: Put four +1/+1 counters on target land you control. It becomes a 0/0 Elemental creature with haste. It's still a land.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(
        TITANIA_GAEA_INCARNATE,
        "Titania, Gaea Incarnate",
        "",
        &["Elemental", "Avatar"],
        0,
        0,
    )
    .legendary()
    .meld_back_face([TITANIA_VOICE_OF_GAEA, ARGOTH_SANCTUM_OF_NATURE])
    .with_color_indicator(&[Color::Green])
    .star_pt(true, true)
    .with_keywords(&[
        Keyword::Reach,
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Haste,
    ])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: lands(),
            toughness: lands(),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Land)
                        .you_own(),
                ),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("When Titania enters, return all land cards from your graveyard to the battlefield tapped."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 4),
                // Rule 611.2a: no duration, so it lasts indefinitely.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Elemental".into()],
                        set_base_pt: Some((0, 0)),
                        add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("{3}{G}: Put four +1/+1 counters on target land you control. It becomes a 0/0 Elemental creature with haste. It's still a land."),
    )
}
