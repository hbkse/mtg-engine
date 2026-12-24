use crate::helpers::*;
use crate::ids::SANDS_OF_DELIRIUM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sands of Delirium: {X}, {T}: Target player mills X cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SANDS_OF_DELIRIUM, "Sands of Delirium", "{3}").with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::X,
            },
        )
        .with_text("{X}, {T}: Target player mills X cards."),
    )
}
