use crate::ids::ANNEX;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Annex: Enchant land (Target a land as you cast this. This card enters attached to that land.)
// You control enchanted land.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ANNEX,
        "Annex",
        "{2}{U}{U}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
