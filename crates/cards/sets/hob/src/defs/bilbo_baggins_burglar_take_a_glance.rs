use crate::ids::BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bilbo Baggins, Burglar: When Bilbo Baggins enters, draw a card.
// // Take a Glance: Scry 2. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE,
        "Bilbo Baggins, Burglar",
        "{2}{U}",
        &["Halfling", "Rogue"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When Bilbo Baggins enters, draw a card."),
    )
    .with_adventure(
        CardDefinition::sorcery(BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE, "Take a Glance", "{U}")
            .with_subtypes(&["Adventure"])
            .spell(vec![], Effect::scry(2)),
    )
}
