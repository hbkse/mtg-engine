use crate::helpers::*;
use crate::ids::SLIPPERY_BOGBONDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Slippery Bogbonder: Flash
// Hexproof
// When this creature enters, put a hexproof counter on target creature. Then move any number of counters from among creatures you control onto that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLIPPERY_BOGBONDER,
        "Slippery Bogbonder",
        "{3}{G}",
        &["Human", "Druid"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Hexproof])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), named("hexproof"), 1),
                // Rule 122.5: any of any kinds, none included.
                Effect::MoveAnyCounters {
                    from: Objects::Matching(creatures_you_control()),
                    to: Objects::Target(0),
                },
            ]),
        )
        .with_text("When this creature enters, put a hexproof counter on target creature. Then move any number of counters from among creatures you control onto that creature."),
    )
}
