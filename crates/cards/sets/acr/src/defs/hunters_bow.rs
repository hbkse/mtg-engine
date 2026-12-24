use crate::helpers::*;
use crate::ids::HUNTERS_BOW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hunter's Bow: When this Equipment enters, attach it to target creature you control. That creature deals damage equal to its power to up to one target creature you don't control.
// Equipped creature has reach and ward {2}.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HUNTERS_BOW, "Hunter's Bow", "{1}{G}", "{1}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::creature().you_control(),
                    TargetSpec::creature().opponent_controls().optional(),
                ],
                Effect::seq(vec![
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::Target(0),
                    },
                    deals_its(Objects::Target(0), DamageTo::Target(1), Quantity::Power),
                ]),
            )
            .with_text("When this Equipment enters, attach it to target creature you control. That creature deals damage equal to its power to up to one target creature you don't control."),
        )
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ward("{2}", 0)),
        }))
}
