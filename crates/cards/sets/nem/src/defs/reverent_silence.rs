use crate::helpers::*;
use crate::ids::REVERENT_SILENCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Reverent Silence: If you control a Forest, rather than pay this spell's mana cost, you may have each other player gain 6 life.
// Destroy all enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REVERENT_SILENCE, "Reverent Silence", "{3}{G}")
        // Rules 118.9 / 119.7.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: Some(control_at_least(
                ObjectFilter::permanent().subtype("Forest"),
                1,
            )),
            additional: vec![Cost::OpponentGainsLife(6)],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )),
        )
}
