use crate::ids::SOULS_MAJESTY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Soul's Majesty: Draw cards equal to the power of target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOULS_MAJESTY, "Soul's Majesty", "{4}{G}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
