use crate::helpers::enters_tapped_unless;
use crate::ids::LUXURY_SUITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Luxury Suite: This land enters tapped unless you have two or more opponents.
// {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(LUXURY_SUITE, "Luxury Suite")
        .with_ability(enters_tapped_unless(Condition::AmountAtLeast {
            // Rule 102.3: how many opponents you have now.
            amount: Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::All(vec![])),
            },
            n: 2,
        }))
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Black,
            ManaType::Red,
        ]))
}
