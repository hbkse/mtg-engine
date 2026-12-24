use crate::ids::APOTHECARY_STOMPER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Apothecary Stomper: Vigilance. When this creature enters, choose one — Put two +1/+1 counters on target creature you control; or you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APOTHECARY_STOMPER,
        "Apothecary Stomper",
        "{4}{G}{G}",
        &["Elephant"],
        4,
        4,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::triggered_modal(
        Trigger::this_enters(),
        None,
        vec![
            (
                vec![TargetSpec::creature().you_control()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                },
            ),
            (vec![], Effect::gain_life(4)),
        ],
        false,
    ).with_text("When this creature enters, choose one —\n• Put two +1/+1 counters on target creature you control.\n• You gain 4 life."))
}
