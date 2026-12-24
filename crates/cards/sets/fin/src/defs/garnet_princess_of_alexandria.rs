use crate::ids::GARNET_PRINCESS_OF_ALEXANDRIA;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Garnet, Princess of Alexandria: Lifelink
// Whenever Garnet attacks, you may remove a lore counter from each of any number of Sagas you control. Put a +1/+1 counter on Garnet for each lore counter removed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARNET_PRINCESS_OF_ALEXANDRIA,
        "Garnet, Princess of Alexandria",
        "{G}{W}",
        &["Human", "Noble", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                // Rule 107.1c: any number, none included ("you may").
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::permanent()
                        .subtype("Saga")
                        .you_control()
                        .with_counter(CounterKind::lore()),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::RemoveCounters {
                    from: Objects::named("chosen"),
                    counter: CounterKind::lore(),
                    count: Amount::Fixed(1),
                }.named("counters"),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::named("counters"),
                },
            ]),
        )
        .with_text("Whenever Garnet attacks, you may remove a lore counter from each of any number of Sagas you control. Put a +1/+1 counter on Garnet for each lore counter removed this way."),
    )
}
