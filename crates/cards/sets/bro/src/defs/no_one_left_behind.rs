use crate::ids::NO_ONE_LEFT_BEHIND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// No One Left Behind: This spell costs {3} less to cast if it targets a creature card with mana value 3 or less.
// Return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NO_ONE_LEFT_BEHIND, "No One Left Behind", "{4}{B}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).max_mana_value(3),
            }),
        })
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
}
