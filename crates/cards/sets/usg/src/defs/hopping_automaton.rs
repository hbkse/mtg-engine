use crate::helpers::*;
use crate::ids::HOPPING_AUTOMATON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Hopping Automaton: {0}: This creature gets -1/-1 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOPPING_AUTOMATON,
        "Hopping Automaton",
        "{3}",
        &["Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{0}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(-1, -1),
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            ]),
        )
        .with_text("{0}: This creature gets -1/-1 and gains flying until end of turn."),
    )
}
