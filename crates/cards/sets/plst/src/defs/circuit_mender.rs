use crate::ids::CIRCUIT_MENDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Circuit Mender: When this creature enters, you gain 2 life.
// When this creature leaves the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CIRCUIT_MENDER, "Circuit Mender", "{3}", &["Insect"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::gain_life(2))
                .with_text("When this creature enters, you gain 2 life."),
        )
        .with_ability(
            Ability::triggered(Trigger::this_leaves(), vec![], Effect::draw(1))
                .with_text("When this creature leaves the battlefield, draw a card."),
        )
}
