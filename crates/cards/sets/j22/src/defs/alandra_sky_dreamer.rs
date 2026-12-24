use crate::helpers::*;
use crate::ids::ALANDRA_SKY_DREAMER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Alandra, Sky Dreamer: Whenever you draw your second card each turn, create a 2/2 blue Drake creature token with flying.
// Whenever you draw your fifth card each turn, Alandra and Drakes you control each get +X/+X until end of turn, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALANDRA_SKY_DREAMER, "Alandra, Sky Dreamer", "{2}{U}{U}", &["Merfolk", "Wizard"], 2, 4)
        .legendary()
        .with_ability(Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::create_tokens(token("j22", token_ids::DRAKE_2_2_BLUE), 1),
        ).with_text("Whenever you draw your second card each turn, create a 2/2 blue Drake creature token with flying."))
        .with_ability(Ability::triggered(
            Trigger::draws(Who::You, Some(5)),
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent().subtype("Drake").you_control(),
                ])),
                power: cards_in_your_hand(),
                toughness: cards_in_your_hand(),
            },
        ).with_text("Whenever you draw your fifth card each turn, Alandra and Drakes you control each get +X/+X until end of turn, where X is the number of cards in your hand."))
}
