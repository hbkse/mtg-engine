use crate::helpers::*;
use crate::ids::RAKSHASA_GRAVECALLER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rakshasa Gravecaller: Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, create two 2/2 black Zombie creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKSHASA_GRAVECALLER,
        "Rakshasa Gravecaller",
        "{4}{B}",
        &["Demon"],
        3,
        6,
    )
    .with_ability(Ability::exploit())
    .with_ability(
        Ability::triggered(
            Trigger::exploits(ObjectFilter::creature()),
            vec![],
            Effect::create_tokens(token("dtk", token_ids::ZOMBIE_2_2_BLACK), 2),
        )
        .with_text(
            "When this creature exploits a creature, create two 2/2 black Zombie creature tokens.",
        ),
    )
}
