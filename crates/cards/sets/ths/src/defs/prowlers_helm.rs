use crate::ids::PROWLERS_HELM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Prowler's Helm: Equipped creature can't be blocked except by Walls.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(PROWLERS_HELM, "Prowler's Helm", "{2}", "{2}").with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().not_subtype("Wall")),
        }),
    )
}
