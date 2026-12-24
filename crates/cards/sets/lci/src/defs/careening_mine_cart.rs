use crate::helpers::*;
use crate::ids::CAREENING_MINE_CART;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Careening Mine Cart: Whenever this Vehicle attacks, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CAREENING_MINE_CART, "Careening Mine Cart", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(
            Ability::when_attacks(Effect::create_tokens(token("lci", token_ids::TREASURE), 1))
                .with_text("Whenever this Vehicle attacks, create a Treasure token."),
        )
        .with_ability(Ability::crew(1))
}
