use crate::helpers::*;
use crate::ids::ABZAN_MONUMENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};

// Abzan Monument: When this artifact enters, search your library for a basic Plains, Swamp, or Forest card, reveal it, put it into your hand, then shuffle.
// {1}{W}{B}{G}, {T}, Sacrifice this artifact: Create an X/X white Spirit creature token, where X is the greatest toughness among creatures you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ABZAN_MONUMENT, "Abzan Monument", "{2}")
        .with_ability(monument_search(["Plains", "Swamp", "Forest"]))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{1}{W}{B}{G}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::sized_tokens(
                    token("tdm", token_ids::SPIRIT_X_X_WHITE),
                    Amount::Fixed(1),
                    Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control()),
                        what: Aggregate::GreatestToughness,
                    },
                ),
            )
            .with_text("{1}{W}{B}{G}, {T}, Sacrifice this artifact: Create an X/X white Spirit creature token, where X is the greatest toughness among creatures you control. Activate only as a sorcery."),
        )
}
