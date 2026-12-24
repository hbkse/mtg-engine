use crate::helpers::*;
use crate::ids::PHYREXIAN_SPLICER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, SpellMode};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Phyrexian Splicer: {2}, {T}, Choose flying, first strike, trample, or shadow: Until end of turn, target creature with the chosen ability loses it and another target creature gains it.
pub fn card() -> CardDefinition {
    let splice = |k: Keyword| {
        SpellMode::new(
            vec![
                TargetSpec::object(ObjectFilter::creature().with_keyword(k)),
                TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
            ],
            Effect::seq(vec![
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![k],
                        ..Default::default()
                    }),
                ),
                Effect::gain_keyword(Objects::Target(1), k),
            ]),
        )
    };
    CardDefinition::artifact(PHYREXIAN_SPLICER, "Phyrexian Splicer", "{2}")
        // Rule 602.2b: the ability is chosen as this is activated, for the targets and
        // the effect alike, as a mode is.
        .with_ability(
            Ability::Activated(ActivatedAbility {
                modes: vec![
                    splice(Keyword::Flying),
                    splice(Keyword::FirstStrike),
                    splice(Keyword::Trample),
                    splice(Keyword::Shadow),
                ],
                ..ActivatedAbility::new(vec![mana("{2}"), Cost::Tap], vec![], Effect::seq(vec![]))
            })
            .with_text("{2}, {T}, Choose flying, first strike, trample, or shadow: Until end of turn, target creature with the chosen ability loses it and another target creature gains it."),
        )
}
