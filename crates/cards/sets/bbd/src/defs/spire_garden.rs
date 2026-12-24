use crate::helpers::enters_tapped_unless;
use crate::ids::SPIRE_GARDEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Spire Garden: This land enters tapped unless you have two or more opponents.
// {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SPIRE_GARDEN, "Spire Garden")
        .with_ability(enters_tapped_unless(Condition::AmountAtLeast {
            // Rule 102.3: how many opponents you have now.
            amount: Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::All(vec![])),
            },
            n: 2,
        }))
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Red,
            ManaType::Green,
        ]))
}
