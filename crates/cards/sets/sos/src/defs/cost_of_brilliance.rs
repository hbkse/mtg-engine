use crate::ids::COST_OF_BRILLIANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Cost of Brilliance: Target player draws two cards and loses 2 life. Put a +1/+1 counter on up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COST_OF_BRILLIANCE, "Cost of Brilliance", "{2}{B}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::creature().optional().separate_word(),
        ],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(2),
            },
            Effect::PutCounters {
                on: Objects::Target(1),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ]),
    )
}
