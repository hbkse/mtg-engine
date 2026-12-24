use crate::ids::OMNATH_LOCUS_OF_MANA;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Omnath, Locus of Mana: You don't lose unspent green mana as steps and phases end.
// Omnath gets +1/+1 for each unspent green mana you have.
pub fn card() -> CardDefinition {
    let green = || Amount::UnspentManaOfType(PlayerRef::Controller, ManaType::Green);
    CardDefinition::creature(
        OMNATH_LOCUS_OF_MANA,
        "Omnath, Locus of Mana",
        "{2}{G}",
        &["Elemental"],
        1,
        1,
    )
    .legendary()
    // Rule 106.4.
    .with_ability(Ability::Static(StaticAbility::KeepUnspentMana {
        mana: Some(ManaType::Green),
        who: Who::You,
    }))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: green(),
        toughness: green(),
    }))
}
