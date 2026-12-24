use crate::helpers::*;
use crate::ids::OUT_OF_TIME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Out of Time: When this enchantment enters, untap all creatures, then those creatures phase out until this enchantment leaves the battlefield. Put a time counter on this enchantment for each creature that phased out this way.
// Vanishing (At the beginning of your upkeep, remove a time counter from this enchantment. When the last is removed, sacrifice it.)
pub fn card() -> CardDefinition {
    let those = || Objects::named("untapped");
    CardDefinition::enchantment(OUT_OF_TIME, "Out of Time", "{1}{W}{W}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                // Every creature, one already untapped included.
                Effect::call("untapped", Objects::Matching(ObjectFilter::creature())),
                Effect::Untap(those()),
                Effect::PhaseOutUntilSourceLeaves {
                    what: those(),
                    tapped: false,
                },
                // Rule 702.26b: those still seen on the battlefield didn't
                // phase out ("can't phase out"); all the others did.
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::time(),
                    count: Amount::Minus(
                        Box::new(Amount::named("untapped")),
                        Box::new(count(ObjectFilter::permanent().among(those()))),
                    ),
                },
            ]))
            .with_text("When this enchantment enters, untap all creatures, then those creatures phase out until this enchantment leaves the battlefield. Put a time counter on this enchantment for each creature that phased out this way."),
        )
        .vanishing(None)
}
