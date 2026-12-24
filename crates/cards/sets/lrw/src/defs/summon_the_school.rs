use crate::helpers::*;
use crate::ids::SUMMON_THE_SCHOOL;
use crate::token_ids;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Summon the School: Create two 1/1 blue Merfolk Wizard creature tokens.
// Tap four untapped Merfolk you control: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUMMON_THE_SCHOOL, "Summon the School", "{3}{W}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Merfolk"])
        // Rule 109.2: any Merfolk permanent, a noncreature one included.
        .with_ability(graveyard_ability(
            vec![Cost::tap_matching(ObjectFilter::permanent().subtype("Merfolk").you_control(), 4)],
            Effect::ReturnToHand(Objects::This),
            None,
            "Tap four untapped Merfolk you control: Return this card from your graveyard to your hand.",
        ))
        .spell(
            vec![],
            Effect::create_tokens(token("lrw", token_ids::MERFOLK_WIZARD), 2),
        )
}
