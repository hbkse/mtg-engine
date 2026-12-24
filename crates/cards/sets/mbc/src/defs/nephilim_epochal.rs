use crate::helpers::*;
use crate::ids::NEPHILIM_EPOCHAL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Nephilim Epochal: When Nephilim Epochal enters, search your library for a Nephilim card, reveal it, put it into your hand, then shuffle.
// Nephilim you control get +1/+1 for each other Nephilim you control and can't be blocked by monocolored creatures.
pub fn card() -> CardDefinition {
    let nephilim = || ObjectFilter::permanent().subtype("Nephilim").you_control();
    // Each other one than the one getting the bonus (rule 611.3a).
    let others = || count(nephilim().not_affected());
    CardDefinition::creature(
        NEPHILIM_EPOCHAL,
        "Nephilim Epochal",
        "{U/R}{R/G}{G/W}{W/B}",
        &["Elder", "Nephilim"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::search_library(
            ObjectFilter::card_in_library().subtype("Nephilim"),
            1,
            CardDestination::Hand,
        ))
        .with_text("When Nephilim Epochal enters, search your library for a Nephilim card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: nephilim(),
        power: others(),
        toughness: others(),
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: nephilim(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().monocolored()),
    }))
}
