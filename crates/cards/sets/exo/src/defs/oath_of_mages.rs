use crate::helpers::*;
use crate::ids::OATH_OF_MAGES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Oath of Mages: At the beginning of each player's upkeep, that player chooses target player who has more life than they do and is their opponent. The first player may have this enchantment deal 1 damage to the second player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OATH_OF_MAGES, "Oath of Mages", "{1}{R}").with_ability(oath(
        "At the beginning of each player's upkeep, that player chooses target player who has more life than they do and is their opponent. The first player may have this enchantment deal 1 damage to the second player.",
        Amount::LifeOf(PlayerRef::ThatPlayer),
        Amount::LifeOf(PlayerRef::ActivePlayer),
        Effect::Optional {
            effect: Box::new(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(1),
            }),
        },
    ))
}
