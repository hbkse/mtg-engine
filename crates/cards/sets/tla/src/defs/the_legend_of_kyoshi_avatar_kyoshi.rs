use crate::helpers::*;
use crate::ids::THE_LEGEND_OF_KYOSHI_AVATAR_KYOSHI;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CharacteristicChanges, Effect, ManaProduce, Objects, PlayerRef,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// The Legend of Kyoshi: (As this Saga enters and after your draw step, add a lore counter.)
// I — Draw cards equal to the greatest power among creatures you control.
// II — Earthbend X, where X is the number of cards in your hand. That land becomes an Island in addition to its other types.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Avatar Kyoshi: Lands you control have trample and hexproof.
// {T}: Add X mana of any one color, where X is the greatest power among creatures you control.
pub fn card() -> CardDefinition {
    let greatest_power = || Amount::Aggregate {
        over: Objects::Matching(creatures_you_control()),
        what: Aggregate::GreatestPower,
    };
    let lands_you_control = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::saga(
        THE_LEGEND_OF_KYOSHI_AVATAR_KYOSHI,
        "The Legend of Kyoshi",
        "{4}{G}{G}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: greatest_power(),
            },
        )
        .with_text("I — Draw cards equal to the greatest power among creatures you control."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![land_you_control()],
            Effect::seq(vec![
                Effect::earthbend_by(0, count(ObjectFilter::card_in_hand().you_control())),
                // Rule 205.1b: a subtype in addition to its other types.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_subtypes: vec!["Island".into()],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("II — Earthbend X, where X is the number of cards in your hand. That land becomes an Island in addition to its other types."),
    )
    .with_ability(
        // Rule 712.11a: it returns with its back face up.
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            THE_LEGEND_OF_KYOSHI_AVATAR_KYOSHI,
            "Avatar Kyoshi",
            "",
            &["Avatar"],
            5,
            4,
        )
        .legendary()
        .with_ability(Ability::grant(lands_you_control(), Keyword::Trample))
        .with_ability(Ability::grant(lands_you_control(), Keyword::Hexproof))
        .with_ability(Ability::Activated(ActivatedAbility {
            // Rule 605.1a: no target, and it could add mana.
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::ChoiceCounted {
                    options: all_colors(),
                    count: greatest_power(),
                }),
            )
        })),
    )
}
