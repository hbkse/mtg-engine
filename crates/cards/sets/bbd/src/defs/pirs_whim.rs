use crate::helpers::artifact_or_enchantment;
use crate::ids::PIRS_WHIM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Pir's Whim: For each player, choose friend or foe. Each friend searches their library for a land card, puts it onto the battlefield tapped, then shuffles. Each foe sacrifices an artifact or enchantment of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PIRS_WHIM, "Pir's Whim", "{3}{G}").spell(
        vec![],
        Effect::friend_or_foe(
            Effect::each_player_finds(
                PlayerRef::EachFriend,
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            ),
            Effect::PlayerSacrifices {
                player: PlayerRef::EachFoe,
                filter: artifact_or_enchantment(),
                count: Amount::Fixed(1),
            },
        ),
    )
}
