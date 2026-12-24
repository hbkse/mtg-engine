use crate::helpers::*;
use crate::ids::BEWITCHING_LEECHCRAFT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Bewitching Leechcraft: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature has "If this creature would untap during your untap step, remove a +1/+1 counter from it instead. If you do, untap it." (Otherwise, it doesn't untap.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BEWITCHING_LEECHCRAFT,
        "Bewitching Leechcraft",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Attached))
            .with_text("When this Aura enters, tap enchanted creature."),
    )
    // Rule 614.6: the untapping is replaced whether or not there's a counter
    // to remove. The ability is the creature's, so "your" is its
    // controller's.
    .with_ability(have(
        ObjectFilter::attached(),
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::UntapsInUntapStep {
                what: ObjectFilter::attached_self(),
            },
            instead: Instead::Effect(Box::new(Effect::seq(vec![
                Effect::RemoveCounters {
                    from: Objects::Triggering,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                }
                .named("removed"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("removed"),
                        n: 1,
                    },
                    Effect::Untap(Objects::Triggering),
                ),
            ]))),
        }),
    ))
}
