use crate::helpers::*;
use crate::ids::MINDWHIP_SLIVER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mindwhip Sliver: All Slivers have "{2}, Sacrifice this permanent: Target player discards a card at random. Activate only as a sorcery."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINDWHIP_SLIVER,
        "Mindwhip Sliver",
        "{2}{B}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(slivers_have(
        Ability::activated_sorcery(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![TargetSpec::player()],
            Effect::DiscardAtRandom {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        )
        .with_text("{2}, Sacrifice this permanent: Target player discards a card at random. Activate only as a sorcery."),
    ))
}
