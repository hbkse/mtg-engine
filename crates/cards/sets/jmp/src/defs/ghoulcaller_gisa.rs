use crate::helpers::*;
use crate::ids::GHOULCALLER_GISA;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ghoulcaller Gisa: {B}, {T}, Sacrifice another creature: Create X 2/2 black Zombie creature tokens, where X is the sacrificed creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GHOULCALLER_GISA, "Ghoulcaller Gisa", "{3}{B}{B}", &["Human", "Wizard"], 3, 4)
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("c14", token_ids::ZOMBIE_2_2_BLACK),
                Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalPowerAsLastExisted,
                },
            ),
        )
        .with_text("{B}, {T}, Sacrifice another creature: Create X 2/2 black Zombie creature tokens, where X is the sacrificed creature's power."),
    )
}
