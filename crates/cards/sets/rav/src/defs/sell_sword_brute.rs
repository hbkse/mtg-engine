use crate::ids::SELL_SWORD_BRUTE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Sell-Sword Brute: When this creature dies, it deals 2 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELL_SWORD_BRUTE,
        "Sell-Sword Brute",
        "{1}{R}",
        &["Human", "Mercenary"],
        2,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::Controller),
            amount: Amount::Fixed(2),
        })
        .with_text("When this creature dies, it deals 2 damage to you."),
    )
}
