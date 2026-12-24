use crate::helpers::*;
use crate::ids::MANOR_GARGOYLE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Manor Gargoyle: Defender
// This creature has indestructible as long as it has defender.
// {1}: Until end of turn, this creature loses defender and gains flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MANOR_GARGOYLE, "Manor Gargoyle", "{5}", &["Gargoyle"], 4, 4)
        .also_type(Artifact)
        .with_keywords(&[Defender])
        // Rules 611.3a / 613.8a: judged in layer 6 after an effect that
        // removes defender, which this depends on.
        .with_ability(self_static(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().with_keyword(Defender),
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Indestructible)),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                // Rule 613.1f: both in layer 6.
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Defender],
                        add_abilities: vec![Ability::Keyword(Flying)],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}: Until end of turn, this creature loses defender and gains flying."),
        )
}
