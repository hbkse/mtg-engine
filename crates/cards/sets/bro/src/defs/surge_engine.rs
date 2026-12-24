use crate::helpers::*;
use crate::ids::SURGE_ENGINE;
use mtg_engine_core::ability::{
    Ability, ActivatedAbility, Keyword::Defender, Restriction, StaticAbility,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Surge Engine: Defender
// {U}: This creature loses defender and gains "This creature can't be blocked."
// {2}{U}: This creature becomes blue and has base power and toughness 5/4. Activate only if this creature doesn't have defender.
// {4}{U}{U}: Draw three cards. Activate only if this creature is blue and only once.
pub fn card() -> CardDefinition {
    let this = || ObjectFilter::attached_self();
    CardDefinition::creature(SURGE_ENGINE, "Surge Engine", "{2}", &["Construct"], 3, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Defender])
        .with_ability(
            // Rule 611.2a: no duration, so it lasts as long as the object
            // stays on the battlefield.
            Ability::activated(
                vec![mana("{U}")],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Defender],
                        add_abilities: vec![Ability::Static(StaticAbility::Restriction {
                            filter: this(),
                            restriction: Restriction::CantBeBlocked,
                        })],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            )
            .with_text("{U}: This creature loses defender and gains \"This creature can't be blocked.\""),
        )
        .with_ability(
            activated(
                vec![mana("{2}{U}")],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_colors: Some(vec![Color::Blue]),
                        set_base_pt: Some((5, 4)),
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
                false,
                false,
                Some(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::creature().without_keyword(Defender),
                }),
            )
            .with_text("{2}{U}: This creature becomes blue and has base power and toughness 5/4. Activate only if this creature doesn't have defender."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                once_ever: true,
                condition: Some(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::creature().color(Color::Blue),
                }),
                ..ActivatedAbility::new(vec![mana("{4}{U}{U}")], vec![], Effect::draw(3))
            })
            .with_text("{4}{U}{U}: Draw three cards. Activate only if this creature is blue and only once."),
        )
}
