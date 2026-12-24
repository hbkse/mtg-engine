use crate::helpers::*;
use crate::ids::NARNAM_COBRA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Narnam Cobra: {G}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(NARNAM_COBRA, "Narnam Cobra", "{2}", &["Snake"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{G}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
            )
            .with_text("{G}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it.)"),
        )
}
