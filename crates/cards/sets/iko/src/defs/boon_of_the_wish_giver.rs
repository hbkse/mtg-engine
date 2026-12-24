use crate::ids::BOON_OF_THE_WISH_GIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Boon of the Wish-Giver: Draw four cards.
// Cycling {1}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        BOON_OF_THE_WISH_GIVER,
        "Boon of the Wish-Giver",
        "{4}{U}{U}",
    )
    .with_ability(Ability::cycling("{1}"))
    .spell(vec![], Effect::draw(4))
}
