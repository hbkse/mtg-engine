use crate::helpers::*;
use crate::ids::STOLEN_BY_THE_FAE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stolen by the Fae: Return target creature with mana value X to its owner's hand. You create X 1/1 blue Faerie creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STOLEN_BY_THE_FAE, "Stolen by the Fae", "{X}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().mana_value_amount(Amount::X),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("eld", token_ids::FAERIE_1_1_BLUE_FLYING),
                Amount::X,
            ),
        ]),
    )
}
