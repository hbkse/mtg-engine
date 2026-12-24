use crate::ids::TAIGAM_MASTER_OPPORTUNIST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Taigam, Master Opportunist: Flurry — Whenever you cast your second spell each turn, copy it, then exile the spell you cast with four time counters on it. If it doesn't have suspend, it gains suspend. (At the beginning of its owner's upkeep, they remove a time counter. When the last is removed, they may play it without paying its mana cost. If it's a creature, it has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAIGAM_MASTER_OPPORTUNIST,
        "Taigam, Master Opportunist",
        "{1}{U}",
        &["Human", "Monk"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            // Rules 707.10 / 702.62a: the copy keeps the spell's targets;
            // the spell leaves the stack for exile with four time counters
            // and gains suspend there.
            Effect::seq(vec![
                Effect::copy_spell_same_targets(Objects::Triggering),
                Effect::exile(Objects::Triggering).named("exiled"),
                Effect::PutCounters {
                    on: Objects::named("exiled"),
                    counter: CounterKind::time(),
                    count: Amount::Fixed(4),
                },
                Effect::gain_suspend(Objects::named("exiled")),
            ]),
        )
        .with_text("Flurry — Whenever you cast your second spell each turn, copy it, then exile the spell you cast with four time counters on it. If it doesn't have suspend, it gains suspend."),
    )
}
