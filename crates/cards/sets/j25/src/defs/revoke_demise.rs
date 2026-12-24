use crate::helpers::*;
use crate::ids::REVOKE_DEMISE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Revoke Demise: This spell costs {2} less to cast if it targets a creature card with mana value 3 or less.
// Return target creature card from your graveyard to the battlefield. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REVOKE_DEMISE, "Revoke Demise", "{4}{B}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).max_mana_value(3),
            }),
        })
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
                Effect::gain_life(2),
            ]),
        )
}
