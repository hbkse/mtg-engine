use crate::ids::NOVEL_NUNCHAKU;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Novel Nunchaku: When this Equipment enters, attach it to target creature you control. When you do, equipped creature fights up to one target creature an opponent controls. (Each deals damage equal to its power to the other.)
// Equipped creature gets +1/+1 and has trample.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(NOVEL_NUNCHAKU, "Novel Nunchaku", "{2}{G}", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::Target(0),
                    }.named("attached"),
                    // Rule 603.12: "when you do" — only if it got attached.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("attached"),
                            n: 1,
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::creature().opponent_controls().optional()],
                            effect: Box::new(Effect::Fight {
                                a: Objects::Attached,
                                b: Objects::Target(0),
                            }),
                        },
                    ),
                ]),
            )
            .with_text("When this Equipment enters, attach it to target creature you control. When you do, equipped creature fights up to one target creature an opponent controls."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
}
