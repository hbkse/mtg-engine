use crate::helpers::*;
use crate::ids::BEORNS_HOSPITALITY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Beorn's Hospitality: Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature you control.
// {5}{G}{G}: This enchantment becomes a Bear creature in addition to its other types and gains "This creature's power and toughness are each equal to the number of lands you control." (This effect doesn't end.)
pub fn card() -> CardDefinition {
    let lands = || count(ObjectFilter::permanent().with_type(Land).you_control());
    CardDefinition::enchantment(BEORNS_HOSPITALITY, "Beorn's Hospitality", "{1}{G}")
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![TargetSpec::object(creatures_you_control())],
                plus_one_counter(Objects::Target(0)),
            )
            .with_text("Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature you control."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{5}{G}{G}")],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![Creature],
                        add_subtypes: strings(&["Bear"]),
                        // Rule 604.3a: a gained P/T ability isn't
                        // characteristic-defining; it applies in layer 7b.
                        add_abilities: vec![Ability::Static(
                            StaticAbility::SetsBasePowerToughness {
                                power: Some(lands()),
                                toughness: Some(lands()),
                            },
                        )],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            )
            .with_text("{5}{G}{G}: This enchantment becomes a Bear creature in addition to its other types and gains \"This creature's power and toughness are each equal to the number of lands you control.\""),
        )
}
