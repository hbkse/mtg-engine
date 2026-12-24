use crate::helpers::*;
use crate::ids::SURVEY_THE_WRECKAGE;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Survey the Wreckage: Destroy target land. Create a 1/1 red Goblin creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SURVEY_THE_WRECKAGE, "Survey the Wreckage", "{4}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::create_tokens(token("rtr", token_ids::GOBLIN_1_1_RED), 1),
        ]),
    )
}
