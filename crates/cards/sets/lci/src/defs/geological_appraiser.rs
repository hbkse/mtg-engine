use crate::ids::GEOLOGICAL_APPRAISER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Geological Appraiser: When this creature enters, if you cast it, discover 3. (Exile cards from the top of your library until you exile a nonland card with mana value 3 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEOLOGICAL_APPRAISER,
        "Geological Appraiser",
        "{2}{R}{R}",
        &["Human", "Artificer"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![],
            Effect::discover(PlayerRef::Controller, Amount::Fixed(3)),
        )
        .with_text("When this creature enters, if you cast it, discover 3."),
    )
}
