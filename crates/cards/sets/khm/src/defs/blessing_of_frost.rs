use crate::helpers::*;
use crate::ids::BLESSING_OF_FROST;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Blessing of Frost: Distribute X +1/+1 counters among any number of creatures you control, where X is the amount of {S} spent to cast this spell. Then draw a card for each creature you control with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLESSING_OF_FROST, "Blessing of Frost", "{3}{G}")
        .with_supertype(Supertype::Snow)
        .spell(
            vec![],
            Effect::seq(vec![
                // Rules 608.2d / 107.4h: divided as it resolves.
                Effect::DistributeCounters {
                    among: ObjectFilter::creature().you_control(),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::SnowManaSpentToCast,
                    },
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(ObjectFilter::creature().you_control().min_power(4)),
                },
            ]),
        )
}
