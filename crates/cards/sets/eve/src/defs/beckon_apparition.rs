use crate::helpers::*;
use crate::ids::BECKON_APPARITION;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Beckon Apparition: Exile target card from a graveyard. Create a 1/1 white and black Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BECKON_APPARITION, "Beckon Apparition", "{W/B}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::create_tokens(token("gtc", token_ids::SPIRIT_1_1_WHITE_BLACK), 1),
        ]),
    )
}
