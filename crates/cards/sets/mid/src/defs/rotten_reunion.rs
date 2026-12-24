use crate::helpers::*;
use crate::ids::ROTTEN_REUNION;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rotten Reunion: Exile up to one target card from a graveyard. Create a 2/2 black Zombie creature token with decayed.
// Flashback {1}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROTTEN_REUNION, "Rotten Reunion", "{B}")
        .with_ability(Ability::flashback("{1}{B}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
            Effect::seq(vec![
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: false,
                },
                Effect::create_tokens(token("mid", token_ids::ZOMBIE_2_2_BLACK_DECAYED), 1),
            ]),
        )
}
