use crate::helpers::*;
use crate::ids::SCRABBLING_SKULLCRAB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Scrabbling Skullcrab: Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, target player mills two cards. (They put the top two cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCRABBLING_SKULLCRAB,
        "Scrabbling Skullcrab",
        "{U}",
        &["Crab", "Skeleton"],
        0,
        3,
    )
    .with_ability(
        Ability::triggered(
            eerie(),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, target player mills two cards."),
    )
}
