use crate::helpers::*;
use crate::ids::WELCOME_TO_JURASSIC_PARK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Welcome to . . .: I — For each opponent, up to one target noncreature artifact they control becomes a 0/4 Wall artifact creature with defender for as long as you control this Saga.
// II — Create a 3/3 green Dinosaur creature token with trample. It gains haste until end of turn.
// III — Destroy all Walls. Exile this Saga, then return it to the battlefield transformed under your control.
// Jurassic Park: Each Dinosaur card in your graveyard has escape. The escape cost is equal to the card's mana cost plus exile three other cards from your graveyard. (You may cast cards from your graveyard for their escape cost.)
// {T}: Add {G} for each Dinosaur you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(WELCOME_TO_JURASSIC_PARK, "Welcome to . . .", "{1}{G}{G}")
        .with_ability(
            // Two players: one opponent, so one optional target.
            Ability::chapter(
                &[1],
                vec![
                    TargetSpec::object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .not_type(CardType::Creature)
                            .opponent_controls(),
                    )
                    .optional(),
                ],
                // Rule 611.2b. Rule 205.1b: an "artifact creature" keeps
                // its other types, and its subtypes that aren't creature
                // types.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Artifact, CardType::Creature],
                            set_subtypes: Some(strings(&["Wall"])),
                            set_base_pt: Some((0, 4)),
                            add_abilities: vec![Ability::Keyword(Keyword::Defender)],
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    }),
                },
            )
            .with_text("I — For each opponent, up to one target noncreature artifact they control becomes a 0/4 Wall artifact creature with defender for as long as you control this Saga."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("rex", token_ids::DINOSAUR_3_3_GREEN_TRAMPLE), 1)
                        .named("created"),
                    Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
                ]),
            )
            .with_text("II — Create a 3/3 green Dinosaur creature token with trample. It gains haste until end of turn."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Matching(ObjectFilter::permanent().subtype("Wall"))),
                    Effect::exile(Objects::This).named("exiled"),
                    Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
                ]),
            )
            .with_text("III — Destroy all Walls. Exile this Saga, then return it to the battlefield transformed under your control."),
        )
        .with_back_face(
            CardDefinition::land(WELCOME_TO_JURASSIC_PARK, "Jurassic Park")
                .legendary()
                // Rules 702.138a / 613.1f: a granted escape.
                .with_ability(Ability::Static(StaticAbility::GrantAbility {
                    filter: ObjectFilter::card_in_graveyard()
                        .you_own()
                        .subtype("Dinosaur"),
                    ability: Box::new(Ability::escape_equal_to_mana_cost(3)),
                }))
                .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Per {
                    mana: ManaType::Green,
                    filter: ObjectFilter::permanent().subtype("Dinosaur").you_control(),
                }))),
        )
}
