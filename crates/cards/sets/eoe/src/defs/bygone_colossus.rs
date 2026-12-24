use crate::ids::BYGONE_COLOSSUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Bygone Colossus: Warp {3} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BYGONE_COLOSSUS,
        "Bygone Colossus",
        "{9}",
        &["Robot", "Giant"],
        9,
        9,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::warp("{3}"))
}
