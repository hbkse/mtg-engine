use crate::helpers::*;
use crate::ids::CORNERED_BY_BLACK_MAGES;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cornered by Black Mages: Target opponent sacrifices a creature of their choice.
// Create a 0/1 black Wizard creature token with "Whenever you cast a noncreature spell, this token deals 1 damage to each opponent."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        CORNERED_BY_BLACK_MAGES,
        "Cornered by Black Mages",
        "{1}{B}{B}",
    )
    .spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
            Effect::create_tokens(token("fin", token_ids::WIZARD_0_1_BLACK), 1),
        ]),
    )
}
