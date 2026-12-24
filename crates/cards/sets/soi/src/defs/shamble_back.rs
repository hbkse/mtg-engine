use crate::helpers::*;
use crate::ids::SHAMBLE_BACK;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shamble Back: Exile target creature card from a graveyard. Create a 2/2 black Zombie creature token. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHAMBLE_BACK, "Shamble Back", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::create_tokens(token("soi", token_ids::ZOMBIE_2_2_BLACK), 1),
            Effect::gain_life(2),
        ]),
    )
}
