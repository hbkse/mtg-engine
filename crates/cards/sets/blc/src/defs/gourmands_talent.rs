use crate::helpers::*;
use crate::ids::GOURMANDS_TALENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gourmand's Talent: (Gain the next level as a sorcery to add its ability.)
// During your turn, artifacts you control are Foods in addition to their other types and have "{2}, {T}, Sacrifice this artifact: You gain 3 life."
// {2}{G}: Level 2
// Whenever you gain life for the first time each turn, create a 3/3 green Raccoon creature token.
// {3}{G}: Level 3
// Whenever you gain life for the first time each turn, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::class(GOURMANDS_TALENT, "Gourmand's Talent", "{G}")
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::SetCharacteristics {
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
                changes: CharacteristicChanges {
                    add_subtypes: vec!["Food".into()],
                    add_abilities: vec![food_ability("artifact")],
                    ..Default::default()
                },
            },
        ))
        .class_level(
            2,
            "{2}{G}",
            vec![
                Ability::triggered(
                    Trigger::gains_life(Who::You, true),
                    vec![],
                    Effect::create_tokens(token("blc", token_ids::RACCOON), 1),
                )
                .with_text("Whenever you gain life for the first time each turn, create a 3/3 green Raccoon creature token."),
            ],
        )
        .class_level(
            3,
            "{3}{G}",
            vec![
                Ability::triggered(
                    Trigger::gains_life(Who::You, true),
                    vec![],
                    plus_counter(Objects::Matching(creatures_you_control())),
                )
                .with_text("Whenever you gain life for the first time each turn, put a +1/+1 counter on each creature you control."),
            ],
        )
}
