use crate::ids::COMBAT_TUTORIAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Combat Tutorial: Target player draws two cards. Put a +1/+1 counter on up to one target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COMBAT_TUTORIAL, "Combat Tutorial", "{2}{U}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::creature().you_control().optional(),
        ],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            Effect::PutCounters {
                on: Objects::Target(1),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ]),
    )
}
