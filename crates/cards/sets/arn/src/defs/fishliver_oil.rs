use crate::ids::FISHLIVER_OIL;
use mtg_engine_core::ability::{Ability, Keyword::Islandwalk, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Fishliver Oil: Enchant creature (Target a creature as you cast this. This card enters attached to that creature.)
// Enchanted creature has islandwalk. (It can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FISHLIVER_OIL,
        "Fishliver Oil",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Islandwalk)),
    }))
}
