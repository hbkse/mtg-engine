use crate::helpers::*;
use crate::ids::HEROIC_REINFORCEMENTS;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Heroic Reinforcements: Create two 1/1 white Soldier creature tokens. Until end of turn, creatures you control get +1/+1 and gain haste.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HEROIC_REINFORCEMENTS, "Heroic Reinforcements", "{2}{R}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("fdn", token_ids::SOLDIER_1_1_WHITE), 2),
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Haste),
        ]),
    )
}
