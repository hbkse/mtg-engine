use crate::ids::OUTBREAK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Outbreak: You may discard a Swamp card rather than pay this spell's mana cost.
// Choose a creature type. All creatures of that type get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OUTBREAK, "Outbreak", "{3}{B}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().subtype("Swamp"),
            )],
            spend_only_mana_from: None,
        })
        // Rule 608.2d: the type is chosen as it resolves.
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseCreatureType,
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().chosen_type()),
                    power: Amount::Fixed(-1),
                    toughness: Amount::Fixed(-1),
                },
            ]),
        )
}
