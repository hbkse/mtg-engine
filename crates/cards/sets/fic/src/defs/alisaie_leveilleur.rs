use crate::ids::ALISAIE_LEVEILLEUR;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Alisaie Leveilleur: Partner with Alphinaud Leveilleur (When this creature enters, target player may put Alphinaud Leveilleur into their hand from their library, then shuffle.)
// First strike
// Dualcast — The second spell you cast each turn costs {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALISAIE_LEVEILLEUR,
        "Alisaie Leveilleur",
        "{2}{W}",
        &["Elf", "Wizard"],
        3,
        2,
    )
    .legendary()
    .partner_with("Alphinaud Leveilleur")
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().nth_spell_this_turn(2),
        amount: 2,
        per: None,
    }))
}
