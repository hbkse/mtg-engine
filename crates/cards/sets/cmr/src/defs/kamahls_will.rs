use crate::helpers::*;
use crate::ids::KAMAHLS_WILL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kamahl's Will: Choose one. If you control a commander as you cast this spell, you may choose both instead.
// • Until end of turn, any number of target lands you control become 1/1 Elemental creatures with vigilance, indestructible, and haste. They're still lands.
// • Choose target creature you don't control. Each creature you control deals damage equal to its power to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KAMAHLS_WILL, "Kamahl's Will", "{3}{G}")
        .modal(vec![
            (
                vec![land_you_control().any_number()],
                Effect::until_end_of_turn(
                    Objects::EachTarget,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Elemental".to_string()],
                        set_base_pt: Some((1, 1)),
                        add_abilities: vec![
                            Ability::Keyword(Keyword::Vigilance),
                            Ability::Keyword(Keyword::Indestructible),
                            Ability::Keyword(Keyword::Haste),
                        ],
                        ..Default::default()
                    }),
                ),
            ),
            (
                vec![TargetSpec::object(opponents_creatures())],
                // Rule 120.4a: all at the same time, each its own power.
                Effect::DealDamage {
                    from: Objects::Matching(creatures_you_control()),
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::DamageSource,
                        what: Quantity::Power,
                    },
                },
            ),
        ])
        // Rules 700.2d / 601.2b: "you may choose both instead", judged as
        // the modes are chosen.
        .choosing_more_if(
            control_at_least(ObjectFilter::permanent().commander(), 1),
            1,
            2,
        )
}
