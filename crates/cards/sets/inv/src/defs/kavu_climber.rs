use crate::ids::KAVU_CLIMBER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kavu Climber: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAVU_CLIMBER, "Kavu Climber", "{3}{G}{G}", &["Kavu"], 3, 3)
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this creature enters, draw a card."),
        )
}
