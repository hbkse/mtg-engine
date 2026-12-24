use crate::helpers::*;
use crate::ids::PEST_CONTROL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Pest Control: Destroy all nonland permanents with mana value 1 or less.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PEST_CONTROL, "Pest Control", "{W}{B}")
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(nonland_permanent().max_mana_value(1))),
        )
        .with_ability(Ability::cycling("{2}"))
}
