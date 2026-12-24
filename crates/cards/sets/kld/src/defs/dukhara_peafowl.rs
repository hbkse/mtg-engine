use crate::helpers::*;
use crate::ids::DUKHARA_PEAFOWL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Dukhara Peafowl: {U}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUKHARA_PEAFOWL, "Dukhara Peafowl", "{4}", &["Bird"], 2, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{U}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("{U}: This creature gains flying until end of turn."),
        )
}
