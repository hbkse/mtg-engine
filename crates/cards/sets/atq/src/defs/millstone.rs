use crate::helpers::*;
use crate::ids::MILLSTONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Millstone: {2}, {T}: Target player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MILLSTONE, "Millstone", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text("{2}, {T}: Target player mills two cards."),
    )
}
