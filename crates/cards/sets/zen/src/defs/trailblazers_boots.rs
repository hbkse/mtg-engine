use crate::ids::TRAILBLAZERS_BOOTS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Trailblazer's Boots: Equipped creature has nonbasic landwalk. (It can't be blocked as long as defending player controls a nonbasic land.)
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRAILBLAZERS_BOOTS, "Trailblazer's Boots", "{2}")
        .with_subtypes(&["Equipment"])
        // Rules 702.14a / 702.14c.
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::landwalk(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            )),
        }))
        .with_ability(Ability::equip("{2}"))
}
