use crate::helpers::*;
use crate::ids::TOUGH_COOKIE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tough Cookie: When this creature enters, create a Food token.
// {2}{G}: Until end of turn, target noncreature artifact you control becomes a 4/4 artifact creature.
// {2}, {T}, Sacrifice this creature: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOUGH_COOKIE,
        "Tough Cookie",
        "{1}{G}",
        &["Food", "Golem"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("woe", token_ids::FOOD), 1))
            .with_text("When this creature enters, create a Food token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .not_type(CardType::Creature)
                    .you_control(),
            )],
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((4, 4)),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
        .with_text("{2}{G}: Until end of turn, target noncreature artifact you control becomes a 4/4 artifact creature."),
    )
    .with_ability(food_ability("creature"))
}
