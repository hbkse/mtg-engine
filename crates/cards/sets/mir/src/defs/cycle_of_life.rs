use crate::ids::CYCLE_OF_LIFE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Cycle of Life: Return this enchantment to its owner's hand: Target creature you cast this turn has base power and toughness 0/1 until your next upkeep. At the beginning of your next upkeep, put a +1/+1 counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CYCLE_OF_LIFE, "Cycle of Life", "{1}{G}{G}").with_ability(
        Ability::activated(
            vec![Cost::ReturnThisToHand],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .cast_by(ControllerFilter::You)
                    .entered_zone_this_turn(),
            )],
            Effect::seq(vec![
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::UntilYourNextUpkeep,
                    effect: Box::new(Effect::set_base_power_toughness(
                        Objects::Target(0),
                        Amount::Fixed(0),
                        Amount::Fixed(1),
                        true,
                    )),
                },
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                ),
            ]),
        )
        .with_text("Return this enchantment to its owner's hand: Target creature you cast this turn has base power and toughness 0/1 until your next upkeep. At the beginning of your next upkeep, put a +1/+1 counter on that creature."),
    )
}
