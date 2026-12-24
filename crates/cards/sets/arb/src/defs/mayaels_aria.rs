use crate::helpers::*;
use crate::ids::MAYAELS_ARIA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Mayael's Aria: At the beginning of your upkeep, put a +1/+1 counter on each creature you control if you control a creature with power 5 or greater. Then you gain 10 life if you control a creature with power 10 or greater. Then you win the game if you control a creature with power 20 or greater.
pub fn card() -> CardDefinition {
    let big = |n: i32| you_control_one(ObjectFilter::creature().min_power(n));
    CardDefinition::enchantment(MAYAELS_ARIA, "Mayael's Aria", "{R}{G}{W}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::when(
                    big(5),
                    Effect::PutCounters {
                        on: Objects::Matching(creatures_you_control()),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                ),
                Effect::when(big(10), Effect::gain_life(10)),
                Effect::when(
                    big(20),
                    Effect::WinGame {
                        player: PlayerRef::Controller,
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, put a +1/+1 counter on each creature you control if you control a creature with power 5 or greater. Then you gain 10 life if you control a creature with power 10 or greater. Then you win the game if you control a creature with power 20 or greater."),
    )
}
