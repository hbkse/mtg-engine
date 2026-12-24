use crate::helpers::*;
use crate::ids::GLEN_ELENDRAS_ANSWER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Glen Elendra's Answer: This spell can't be countered.
// Counter all spells your opponents control and all abilities your opponents control. Create a 1/1 blue and black Faerie creature token with flying for each spell and ability countered this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLEN_ELENDRAS_ANSWER, "Glen Elendra's Answer", "{2}{U}{U}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::counter_all(
                    Some(ObjectFilter::spell().opponent_controls()),
                    Some(Who::Opponent),
                )
                .named("countered"),
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("ecl", token_ids::FAERIE_1_1_BLUE_BLACK)),
                    count: Amount::named("countered"),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            ]),
        )
}
