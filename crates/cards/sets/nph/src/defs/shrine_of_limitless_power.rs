use crate::helpers::*;
use crate::ids::SHRINE_OF_LIMITLESS_POWER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Shrine of Limitless Power: At the beginning of your upkeep and whenever you cast a black spell, put a charge counter on this artifact.
// {4}, {T}, Sacrifice this artifact: Target player discards a card for each charge counter on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SHRINE_OF_LIMITLESS_POWER, "Shrine of Limitless Power", "{3}")
        .with_ability(shrine_charge(Color::Black))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::player()],
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(charge_counters()),
                },
            )
            .with_text("{4}, {T}, Sacrifice this artifact: Target player discards a card for each charge counter on this artifact."),
        )
}
