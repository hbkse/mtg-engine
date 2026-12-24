use crate::helpers::ice_age::doesnt_untap;
use crate::helpers::*;
use crate::ids::ENERGY_STORM;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Energy Storm: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Prevent all damage that would be dealt by instant and sorcery spells.
// Creatures with flying don't untap during their controllers' untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENERGY_STORM, "Energy Storm", "{1}{W}")
        .with_ability(Ability::cumulative_upkeep("{1}"))
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: None,
            from: Some(instant_or_sorcery_spell()),
            amount: PreventionAmount::All,
            then: None,
        }))
        .with_ability(doesnt_untap(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ))
}
