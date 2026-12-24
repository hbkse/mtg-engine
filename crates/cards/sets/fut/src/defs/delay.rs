use crate::ids::DELAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CounteredDestination, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Delay: Counter target spell. If the spell is countered this way, exile it with three time counters on it instead of putting it into its owner's graveyard. If it doesn't have suspend, it gains suspend. (At the beginning of its owner's upkeep, they remove a time counter. When the last is removed, they may play it without paying its mana cost. If it's a creature, it has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DELAY, "Delay", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            // Rules 701.6a / 614.1a: exiled instead of the graveyard; a spell
            // that can't be countered isn't, and nothing more happens.
            Effect::CounterInstead {
                target: 0,
                spells: ObjectFilter::spell(),
                to: CounteredDestination::Exile,
            }
            .named("countered"),
            Effect::PutCounters {
                on: Objects::named("countered"),
                counter: CounterKind::time(),
                count: Amount::Fixed(3),
            },
            Effect::gain_suspend(Objects::named("countered")),
        ]),
    )
}
