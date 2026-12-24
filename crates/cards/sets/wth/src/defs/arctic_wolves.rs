use crate::ids::ARCTIC_WOLVES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Arctic Wolves: Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCTIC_WOLVES, "Arctic Wolves", "{3}{G}{G}", &["Wolf"], 4, 5)
        .with_ability(Ability::cumulative_upkeep("{2}"))
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this creature enters, draw a card."),
        )
}
