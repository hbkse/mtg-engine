use crate::helpers::*;
use crate::ids::SANCTUM_OF_SHATTERED_HEIGHTS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sanctum of Shattered Heights: {1}, Discard a land card or Shrine card: Sanctum of Shattered Heights deals X damage to target creature or planeswalker, where X is the number of Shrines you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        SANCTUM_OF_SHATTERED_HEIGHTS,
        "Sanctum of Shattered Heights",
        "{2}{R}",
    )
    .legendary()
    .with_subtypes(&["Shrine"])
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::DiscardMatching(ObjectFilter::card_in_hand().any_of(vec![
                    ObjectFilter::card_in_hand().with_type(CardType::Land),
                    ObjectFilter::card_in_hand().subtype("Shrine"),
                ])),
            ],
            vec![TargetSpec::creature_or_planeswalker()],
            // Rule 608.2h: X is counted as the ability resolves.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: shrines_you_control(),
            },
        )
        .with_text("{1}, Discard a land card or Shrine card: Sanctum of Shattered Heights deals X damage to target creature or planeswalker, where X is the number of Shrines you control."),
    )
}
