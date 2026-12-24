use crate::helpers::*;
use crate::ids::FRONTIER_SIEGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Frontier Siege: As this enchantment enters, choose Khans or Dragons.
// • Khans — At the beginning of each of your main phases, add {G}{G}.
// • Dragons — Whenever a creature you control with flying enters, you may have it fight target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FRONTIER_SIEGE, "Frontier Siege", "{3}{G}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::AnchorWord))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(0),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::AnyOf(vec![
                            Trigger::step_begins(Step::PrecombatMain, Who::You),
                            Trigger::step_begins(Step::PostcombatMain, Who::You),
                        ]),
                        vec![],
                        Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green])),
                    )
                    .with_text("At the beginning of each of your main phases, add {G}{G}."),
                ),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(1),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::enters(creatures_you_control().with_keyword(Keyword::Flying)),
                        vec![TargetSpec::object(opponents_creature())],
                        Effect::Optional {
                            effect: Box::new(Effect::Fight { a: Objects::Triggering, b: Objects::Target(0) }),
                        },
                    )
                    .with_text("Whenever a creature you control with flying enters, you may have it fight target creature you don't control."),
                ),
            },
        ))
}
