use crate::helpers::*;
use crate::ids::SPIDER_MAN_TO_THE_RESCUE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Spider-Man, To the Rescue: Flash
// Reach, vigilance
// No One Dies! — When Spider-Man enters, you may tap him. When you do, another target nonattacking creature you control gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_MAN_TO_THE_RESCUE,
        "Spider-Man, To the Rescue",
        "{2}{G/W}",
        &["Spider", "Human", "Hero"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Flash, Reach, Vigilance])
    .with_ability(
        // "You may tap him" only while he's an untapped permanent (rule
        // 701.26a); "when you do" is a reflexive trigger (rule 603.12).
        Ability::when_enters(Effect::when(
            Condition::AmountAtLeast {
                amount: count(ObjectFilter::attached_self().tapped(false)),
                n: 1,
            },
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Tap(Objects::This),
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            ObjectFilter::creature()
                                .you_control()
                                .other()
                                .with(!Predicate::Attacking),
                        )],
                        effect: Box::new(Effect::gain_keyword(Objects::Target(0), Indestructible)),
                    },
                ])),
            },
        ))
        .with_text("No One Dies! — When Spider-Man enters, you may tap him. When you do, another target nonattacking creature you control gains indestructible until end of turn."),
    )
}
