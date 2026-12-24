use crate::helpers::ice_age::put_from_hand;
use crate::helpers::*;
use crate::ids::DIDGERIDOO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Didgeridoo: {3}: You may put a Minotaur permanent card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DIDGERIDOO, "Didgeridoo", "{1}").with_ability(
        Ability::activated(vec![mana("{3}")], vec![], put_from_hand("Minotaur")).with_text(
            "{3}: You may put a Minotaur permanent card from your hand onto the battlefield.",
        ),
    )
}
