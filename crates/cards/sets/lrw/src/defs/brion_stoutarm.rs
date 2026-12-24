use crate::helpers::*;
use crate::ids::BRION_STOUTARM;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Brion Stoutarm: Lifelink
// {R}, {T}, Sacrifice another creature: Brion Stoutarm deals damage equal to the sacrificed creature's power to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRION_STOUTARM,
        "Brion Stoutarm",
        "{2}{R}{W}",
        &["Giant", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::activated(
            vec![
                mana("{R}"),
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("{R}, {T}, Sacrifice another creature: Brion Stoutarm deals damage equal to the sacrificed creature's power to target player or planeswalker."),
    )
}
