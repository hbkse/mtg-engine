use crate::helpers::*;
use crate::ids::INFINITE_REFLECTION;
use mtg_engine_core::ability::{
    Ability, CopyExceptions, Instead, ProposedEvent, StaticAbility, Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Infinite Reflection: Enchant creature
// When this Aura enters attached to a creature, each other nontoken creature you control becomes a copy of that creature.
// Nontoken creatures you control enter as a copy of enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INFINITE_REFLECTION,
        "Infinite Reflection",
        "{5}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            // "Enters attached to a creature" (rule 603.4).
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent()
                    .with(Predicate::AttachedTo(Box::new(ObjectFilter::creature()))),
            },
            vec![],
            Effect::BecomeCopy {
                what: Objects::Matching(
                    creatures_you_control()
                        .token(false)
                        .except(ObjectFilter::attached()),
                ),
                of: Objects::Attached,
                except: CopyExceptions::default(),
                keep_this_ability: false,
                until_end_of_turn: false,
            },
        )
        .with_text("When this Aura enters attached to a creature, each other nontoken creature you control becomes a copy of that creature."),
    )
    // Rules 614.1c / 707.5: as each enters (its own "enters" abilities
    // aren't there to trigger).
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Enters {
            what: creatures_you_control().token(false),
        },
        instead: Instead::EnterAsCopyOf(ObjectFilter::attached()),
    }))
}
