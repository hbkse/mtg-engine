use crate::ids::NEEDLE_SPECTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Needle Specter: Flying
// Wither (This deals damage to creatures in the form of -1/-1 counters.)
// Whenever this creature deals combat damage to a player, that player discards that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEEDLE_SPECTER,
        "Needle Specter",
        "{1}{B}{B}",
        &["Specter"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Wither])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Discard {
                player: PlayerRef::Triggering,
                count: Some(Amount::EventAmount),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, that player discards that many cards."),
    )
}
