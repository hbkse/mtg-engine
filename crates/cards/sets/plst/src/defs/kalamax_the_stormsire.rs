use crate::helpers::*;
use crate::ids::KALAMAX_THE_STORMSIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Kalamax, the Stormsire: Whenever you cast your first instant spell each turn, if Kalamax is tapped, copy that spell. You may choose new targets for the copy.
// Whenever you copy an instant spell, put a +1/+1 counter on Kalamax.
pub fn card() -> CardDefinition {
    let instant = || ObjectFilter::spell().with_type(CardType::Instant);
    CardDefinition::creature(
        KALAMAX_THE_STORMSIRE,
        "Kalamax, the Stormsire",
        "{1}{G}{U}{R}",
        &["Elemental", "Dinosaur"],
        4,
        4,
    )
    .legendary()
    // Rule 603.4: Kalamax must be tapped as you cast the spell, and still
    // be tapped (or have been as it last existed) as this resolves.
    .with_ability(
        Ability::triggered_if(
            Trigger::casts_nth(Who::You, instant(), 1),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().tapped(true),
            },
            vec![],
            Effect::copy_spell(Objects::Triggering),
        )
        .with_text("Whenever you cast your first instant spell each turn, if Kalamax is tapped, copy that spell. You may choose new targets for the copy."),
    )
    // Rule 707.10: once for each copy put onto the stack.
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::copied(Who::You, instant())),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you copy an instant spell, put a +1/+1 counter on Kalamax."),
    )
}
