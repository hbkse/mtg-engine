use crate::ids::HINATA_DAWN_CROWNED;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Hinata, Dawn-Crowned: Flying, trample
// Spells you cast cost {1} less to cast for each target.
// Spells your opponents cast cost {1} more to cast for each target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HINATA_DAWN_CROWNED,
        "Hinata, Dawn-Crowned",
        "{1}{U}{R}{W}",
        &["Kirin", "Spirit"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying, Trample])
    // Rule 601.2f: counted with the spell's chosen targets, each object or
    // player once (the card's ruling).
    .with_ability(Ability::Static(StaticAbility::CostReductionBy {
        spells: ObjectFilter::spell(),
        amount: Amount::TargetsChosen,
    }))
    .with_ability(Ability::Static(StaticAbility::CostIncreaseBy {
        spells: ObjectFilter::spell().opponent_controls(),
        amount: Amount::TargetsChosen,
    }))
}
