use crate::helpers::*;
use crate::ids::GRAVEYARD_SHIFT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Graveyard Shift: This spell has flash as long as there are five or more mana values among cards in your graveyard.
// Return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    // Obscura: five or more different mana values among cards in your graveyard.
    let five_mana_values = Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
            what: Aggregate::DistinctManaValues,
        },
        n: 5,
    };
    CardDefinition::sorcery(GRAVEYARD_SHIFT, "Graveyard Shift", "{4}{B}")
        .with_ability(Ability::has_flash_as_long_as(five_mana_values))
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
}
