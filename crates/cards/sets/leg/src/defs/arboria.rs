use crate::ids::ARBORIA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Arboria: Creatures can't attack a player unless that player cast a spell or put a nontoken permanent onto the battlefield during their last turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARBORIA, "Arboria", "{2}{G}{G}")
        .with_supertype(Supertype::World)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature(),
            // "You" is the player who would be attacked. A token isn't put
            // onto the battlefield by a player (`GameEvent::Entered`).
            restriction: Restriction::CantAttackPlayerUnless(Condition::Any(vec![
                Condition::Happened {
                    event: EventFilter::cast(Who::You, ObjectFilter::spell()),
                    window: Window::YourLastTurn,
                },
                Condition::Happened {
                    event: EventFilter::puts_onto_battlefield(Who::You, ObjectFilter::permanent()),
                    window: Window::YourLastTurn,
                },
            ])),
        }))
}
