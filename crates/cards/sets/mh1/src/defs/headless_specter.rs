use crate::helpers::*;
use crate::ids::HEADLESS_SPECTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Headless Specter: Flying
// Hellbent — Whenever this creature deals combat damage to a player, if you have no cards in hand, that player discards a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEADLESS_SPECTER,
        "Headless Specter",
        "{1}{B}{B}",
        &["Specter"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_deals_combat_damage_to_player(),
            hellbent(),
            vec![],
            Effect::DiscardAtRandom {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Hellbent — Whenever this creature deals combat damage to a player, if you have no cards in hand, that player discards a card at random."),
    )
}
