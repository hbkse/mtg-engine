use crate::helpers::*;
use crate::ids::LONIS_GENETICS_EXPERT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Lonis, Genetics Expert: Evolve (Whenever a creature you control enters, if that creature has greater power or toughness than this creature, put a +1/+1 counter on this creature.)
// Whenever one or more +1/+1 counters are put on Lonis, investigate that many times.
// Whenever you sacrifice a Clue, put a +1/+1 counter on another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LONIS_GENETICS_EXPERT, "Lonis, Genetics Expert", "{1}{G/U}{G/U}", &["Snake", "Elf", "Detective"], 1, 2)
        .legendary()
        .with_ability(Ability::evolve())
        .with_ability(
            Ability::triggered(
                Trigger::counters_put(
                    ObjectFilter::attached_self(),
                    CounterKind::PlusOnePlusOne,
                    Who::Any,
                ),
                vec![],
                Effect::investigate_by(PlayerRef::Controller, Amount::EventAmount),
            )
            .with_text("Whenever one or more +1/+1 counters are put on Lonis, investigate that many times."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Sacrificed)
                        .by(Who::You)
                        .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Clue")),
                ),
                vec![TargetSpec::object(creatures_you_control().other())],
                plus_one(Objects::Target(0), 1),
            )
            .with_text("Whenever you sacrifice a Clue, put a +1/+1 counter on another target creature you control."),
        )
}
