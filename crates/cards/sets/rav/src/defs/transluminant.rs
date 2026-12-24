use crate::helpers::*;
use crate::ids::TRANSLUMINANT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Transluminant: {W}, Sacrifice this creature: Create a 1/1 white Spirit creature token with flying at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRANSLUMINANT, "Transluminant", "{1}{G}", &["Dryad", "Shaman"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{W}"), Cost::SacrificeThis],
                vec![],
                at_next_end_step(Effect::create_tokens(
                    token("rav", token_ids::SPIRIT_1_1_WHITE_FLYING),
                    1,
                )),
            )
            .with_text("{W}, Sacrifice this creature: Create a 1/1 white Spirit creature token with flying at the beginning of the next end step."),
        )
}
