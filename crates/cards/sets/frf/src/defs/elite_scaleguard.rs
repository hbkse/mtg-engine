use crate::ids::ELITE_SCALEGUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Elite Scaleguard: When this creature enters, bolster 2. (Choose a creature with the least toughness among creatures you control and put two +1/+1 counters on it.)
// Whenever a creature you control with a +1/+1 counter on it attacks, tap target creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELITE_SCALEGUARD, "Elite Scaleguard", "{4}{W}", &["Human", "Soldier"], 2, 3)
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::bolster(Amount::Fixed(2)))
            .with_text("When this creature enters, bolster 2."),
    )
        .with_ability(
            Ability::triggered(
                Trigger::attacks(
                    ObjectFilter::creature()
                        .you_control()
                        .with_counter(CounterKind::PlusOnePlusOne),
                ),
                vec![TargetSpec::object(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                )],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("Whenever a creature you control with a +1/+1 counter on it attacks, tap target creature defending player controls."),
        )
}
