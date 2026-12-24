use crate::ids::COLD_EYED_SELKIE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cold-Eyed Selkie: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// Whenever this creature deals combat damage to a player, you may draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLD_EYED_SELKIE,
        "Cold-Eyed Selkie",
        "{1}{G/U}{G/U}",
        &["Merfolk", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Islandwalk])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::EventAmount,
                }),
            },
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, you may draw that many cards.",
        ),
    )
}
