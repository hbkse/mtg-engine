use crate::helpers::*;
use crate::ids::HAUNTED_PLATE_MAIL;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Haunted Plate Mail: Equipped creature gets +4/+4.
// {0}: Until end of turn, this permanent becomes a 4/4 Spirit artifact creature that's no longer an Equipment. Activate only if you control no creatures.
// Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HAUNTED_PLATE_MAIL, "Haunted Plate Mail", "{4}", "{4}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 4))
        .with_ability({
            let Ability::Activated(awaken) = Ability::activated(
                vec![mana("{0}")],
                vec![],
                // Rules 205.1a / 613.1d: a Spirit creature, no longer an
                // Equipment (still an artifact).
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        // Rule 205.1b: any other creature types are replaced.
                        set_subtypes: Some(vec!["Spirit".into()]),
                        lose_subtypes: vec!["Equipment".into()],
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    }),
                ),
            ) else {
                unreachable!()
            };
            // Rule 602.5c: "activate only if you control no creatures".
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: count(ObjectFilter::creature().you_control()),
                    n: 1,
                }))),
                ..awaken
            })
            .with_text("{0}: Until end of turn, this permanent becomes a 4/4 Spirit artifact creature that's no longer an Equipment. Activate only if you control no creatures.")
        })
}
