use crate::helpers::*;
use crate::ids::KNIGHT_OF_THE_LAST_BREATH;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Knight of the Last Breath: {3}, Sacrifice another nontoken creature: Create a 1/1 white and black Spirit creature token with flying.
// Afterlife 3 (When this creature dies, create three 1/1 white and black Spirit creature tokens with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_THE_LAST_BREATH,
        "Knight of the Last Breath",
        "{5}{W}{B}",
        &["Giant", "Knight"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}"),
                Cost::SacrificeMatching(creatures_you_control().other().token(false)),
            ],
            vec![],
            Effect::create_tokens(token("rna", token_ids::SPIRIT_1_1_WHITE_BLACK), 1),
        )
        .with_text("{3}, Sacrifice another nontoken creature: Create a 1/1 white and black Spirit creature token with flying."),
    )
    .with_ability(Ability::afterlife(3))
}
