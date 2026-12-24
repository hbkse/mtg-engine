use crate::ids::THORIN_MOUNTAIN_KING;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thorin, Mountain-king: Trample
// When Thorin enters, attach any number of target Equipment you control to target creature you control. When one or more Equipment become attached to that creature this way, that creature deals damage equal to its power to up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORIN_MOUNTAIN_KING,
        "Thorin, Mountain-king",
        "{3}{R}",
        &["Dwarf", "Noble"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // The creature first: an "any number of targets" spec is last.
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(ObjectFilter::permanent().subtype("Equipment").you_control())
                    .any_number()
                    .separate_word(),
            ],
            Effect::seq(vec![
                // Each target Equipment (rule 701.3b: the target creature,
                // not being one, isn't attached to itself).
                Effect::Attach {
                    what: Objects::EachTarget,
                    to: Objects::Target(0),
                }.named("attached"),
                // Rule 603.12: the reflexive ability sees the creature as
                // the first of its parent's targets, after its own.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("attached"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::creature().optional()],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::Target(1),
                            to: DamageTo::Target(0),
                            amount: Amount::Quantity {
                                of: Objects::Target(1),
                                what: Quantity::Power,
                            },
                        }),
                    },
                ),
            ]),
        )
        .with_text("When Thorin enters, attach any number of target Equipment you control to target creature you control. When one or more Equipment become attached to that creature this way, that creature deals damage equal to its power to up to one target creature."),
    )
}
