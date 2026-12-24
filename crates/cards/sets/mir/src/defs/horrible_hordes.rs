use crate::ids::HORRIBLE_HORDES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Horrible Hordes: Rampage 1 (Whenever this creature becomes blocked, it gets +1/+1 until end of turn for each creature blocking it beyond the first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HORRIBLE_HORDES, "Horrible Hordes", "{3}", &["Spirit"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::rampage(1))
}
