use crate::ids::CROSSWINDS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Crosswinds: Creatures with flying get -2/-0.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CROSSWINDS, "Crosswinds", "{1}{G}").with_ability(Ability::Static(
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().with_keyword(Keyword::Flying),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(0),
        },
    ))
}
