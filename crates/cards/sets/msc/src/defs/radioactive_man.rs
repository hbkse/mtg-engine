use crate::ids::RADIOACTIVE_MAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Radioactive Man: Deathtouch
// Whenever Radioactive Man deals combat damage to a player, that player loses half their life, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RADIOACTIVE_MAN,
        "Radioactive Man",
        "{4}{B}",
        &["Human", "Scientist", "Villain"],
        3,
        5,
    )
    .legendary()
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
        .with_text("Whenever Radioactive Man deals combat damage to a player, that player loses half their life, rounded up."),
    )
}
