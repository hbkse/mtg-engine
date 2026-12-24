use crate::helpers::enters_tapped_unless;
use crate::ids::SEA_OF_CLOUDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Sea of Clouds: This land enters tapped unless you have two or more opponents.
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SEA_OF_CLOUDS, "Sea of Clouds")
        .with_ability(enters_tapped_unless(Condition::AmountAtLeast {
            // Rule 102.3: how many opponents you have now.
            amount: Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::All(vec![])),
            },
            n: 2,
        }))
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::White,
            ManaType::Blue,
        ]))
}
