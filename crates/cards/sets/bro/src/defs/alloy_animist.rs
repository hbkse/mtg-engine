use crate::helpers::*;
use crate::ids::ALLOY_ANIMIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Alloy Animist: {2}{G}: Until end of turn, target noncreature artifact you control becomes a 4/4 artifact creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALLOY_ANIMIST, "Alloy Animist", "{G}", &["Human", "Druid"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}")],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with(mtg_engine_core::target::Predicate::Type(vec![
                            CardType::Artifact,
                        ]))
                        .not_type(CardType::Creature)
                        .you_control(),
                )],
                // Rule 205.1b: "becomes a 4/4 artifact creature" keeps its
                // other types and subtypes; base power and toughness 4/4.
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{2}{G}: Until end of turn, target noncreature artifact you control becomes a 4/4 artifact creature."),
        )
}
