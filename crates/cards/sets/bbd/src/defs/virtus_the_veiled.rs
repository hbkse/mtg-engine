use crate::ids::VIRTUS_THE_VEILED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Virtus the Veiled: Partner with Gorm the Great (When this creature enters, target player may put Gorm into their hand from their library, then shuffle.)
// Deathtouch
// Whenever Virtus deals combat damage to a player, that player loses half their life, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIRTUS_THE_VEILED,
        "Virtus the Veiled",
        "{2}{B}",
        &["Azra", "Assassin"],
        1,
        1,
    )
    .legendary()
    // Rule 702.124j.
    .partner_with("Gorm the Great")
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Triggering,
                amount: Amount::Half {
                    of: Box::new(Amount::LifeOf(PlayerRef::Triggering)),
                    round_up: true,
                },
            },
        )
        .with_text("Whenever Virtus deals combat damage to a player, that player loses half their life, rounded up."),
    )
}
