use crate::helpers::*;
use crate::ids::SOUL_IMMOLATION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};

// Soul Immolation: As an additional cost to cast this spell, blight X. X can't be greater than the greatest toughness among creatures you control. (Put X -1/-1 counters on a creature you control.)
// Soul Immolation deals X damage to each opponent and each creature they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOUL_IMMOLATION, "Soul Immolation", "{3}{R}{R}")
        .with_ability(Ability::AdditionalCost(Cost::BlightX {
            max: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::GreatestToughness,
            },
        }))
        .spell(
            vec![],
            // Rule 120.4d: one instruction, all at once.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Players(PlayerRef::EachOpponent),
                    DamageTo::Each(opponents_creatures()),
                ]),
                amount: Amount::X,
            },
        )
}
