use crate::ids::PLAGUE_MYR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType;

// Plague Myr: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLAGUE_MYR, "Plague Myr", "{2}", &["Phyrexian", "Myr"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Infect])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
