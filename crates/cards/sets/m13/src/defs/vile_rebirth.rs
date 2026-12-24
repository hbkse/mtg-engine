use crate::helpers::*;
use crate::ids::VILE_REBIRTH;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vile Rebirth: Exile target creature card from a graveyard. Create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VILE_REBIRTH, "Vile Rebirth", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().with_type(Creature),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::create_tokens(token("m20", token_ids::ZOMBIE_2_2_BLACK), 1),
        ]),
    )
}
