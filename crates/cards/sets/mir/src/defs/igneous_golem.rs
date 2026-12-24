use crate::helpers::*;
use crate::ids::IGNEOUS_GOLEM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Igneous Golem: {2}: This creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IGNEOUS_GOLEM, "Igneous Golem", "{5}", &["Golem"], 3, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            )
            .with_text("{2}: This creature gains trample until end of turn."),
        )
}
