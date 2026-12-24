use crate::ids::BOND_OF_AGONY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Bond of Agony: As an additional cost to cast this spell, pay X life.
// Each other player loses X life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOND_OF_AGONY, "Bond of Agony", "{X}{B}")
        // Rule 107.3: X is chosen as the additional cost is announced.
        .with_ability(Ability::AdditionalCost(Cost::PayXLife))
        .spell(
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::X,
            },
        )
}
