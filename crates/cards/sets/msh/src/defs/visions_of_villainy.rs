use crate::helpers::*;
use crate::ids::VISIONS_OF_VILLAINY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Visions of Villainy: This spell costs {1} less to cast if you control a Villain.
// You draw two cards and lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VISIONS_OF_VILLAINY, "Visions of Villainy", "{2}{B}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(control_at_least(
                ObjectFilter::permanent().subtype("Villain"),
                1,
            )),
        })
        .spell(
            vec![],
            Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::Controller)]),
        )
}
