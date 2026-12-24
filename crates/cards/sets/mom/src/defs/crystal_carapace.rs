use crate::ids::CRYSTAL_CARAPACE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Crystal Carapace: Enchant creature
// Enchanted creature gets +3/+3 and has ward {2}.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CRYSTAL_CARAPACE,
        "Crystal Carapace",
        "{3}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ward("{2}", 0)),
    }))
    .with_ability(Ability::cycling("{2}"))
}
