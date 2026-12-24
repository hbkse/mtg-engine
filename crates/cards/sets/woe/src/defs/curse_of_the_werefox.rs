use crate::helpers::*;
use crate::ids::CURSE_OF_THE_WEREFOX;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Curse of the Werefox: Create a Monster Role token attached to target creature you control. When you do, that creature fights up to one target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CURSE_OF_THE_WEREFOX, "Curse of the Werefox", "{2}{G}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::seq(vec![
            create_role(token_ids::MONSTER, Objects::Target(0)).named("created"),
            // Rule 603.12: "when you do" (a Role was created). Its own
            // target is first; the creature the Role is on rides after it.
            Effect::when(
                Condition::Matches {
                    what: Objects::named("created"),
                    filter: ObjectFilter::permanent().subtype("Role"),
                },
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(opponents_creature()).optional()],
                    effect: Box::new(Effect::Fight {
                        a: Objects::Target(1),
                        b: Objects::Target(0),
                    }),
                },
            ),
        ]),
    )
}
