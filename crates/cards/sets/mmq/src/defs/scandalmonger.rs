use crate::helpers::*;
use crate::ids::SCANDALMONGER;
use mtg_engine_core::ability::{Ability, Activator};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Scandalmonger: {2}: Target player discards a card. Any player may activate this ability but only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCANDALMONGER,
        "Scandalmonger",
        "{3}{B}",
        &["Boar", "Monger"],
        3,
        3,
    )
    .with_ability(
        // Rules 602.1b, 602.5d: any player, with sorcery timing.
        Ability::activated_sorcery(
            vec![mana("{2}")],
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .activated_by(Activator::AnyPlayer)
        .with_text("{2}: Target player discards a card. Any player may activate this ability but only as a sorcery."),
    )
}
