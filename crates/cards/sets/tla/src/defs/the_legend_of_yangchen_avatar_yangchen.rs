use crate::ids::THE_LEGEND_OF_YANGCHEN_AVATAR_YANGCHEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// The Legend of Yangchen: (As this Saga enters and after your draw step, add a lore counter.)
// I — Starting with you, each player chooses up to one permanent with mana value 3 or greater from among permanents your opponents control. Exile those permanents.
// II — You may have target opponent draw three cards. If you do, draw three cards.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Avatar Yangchen: Flying
// Whenever you cast your second spell each turn, airbend up to one other target nonland permanent. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        THE_LEGEND_OF_YANGCHEN_AVATAR_YANGCHEN,
        "The Legend of Yangchen",
        "{3}{W}{W}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayerStartingWithYou,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::permanent()
                            .min_mana_value(3)
                            .controlled_by(ControllerFilter::Opponent),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }),
                }.named("chosen"),
                Effect::exile(Objects::named("chosen")),
            ]),
        )
        .with_text("I — Starting with you, each player chooses up to one permanent with mana value 3 or greater from among permanents your opponents control. Exile those permanents."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![TargetSpec::opponent()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(3),
                    },
                    Effect::draw(3),
                ])),
            },
        )
        .with_text("II — You may have target opponent draw three cards. If you do, draw three cards."),
    )
    .with_ability(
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
            THE_LEGEND_OF_YANGCHEN_AVATAR_YANGCHEN,
            "Avatar Yangchen",
            "",
            &["Avatar"],
            4,
            5,
        )
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .not_type(CardType::Land)
                        .other(),
                )
                .optional()],
                Effect::airbend(Objects::Target(0)),
            )
            .with_text("Whenever you cast your second spell each turn, airbend up to one other target nonland permanent."),
        ),
    )
}
