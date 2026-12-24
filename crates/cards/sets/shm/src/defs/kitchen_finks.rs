use crate::ids::KITCHEN_FINKS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kitchen Finks: When this creature enters, you gain 2 life.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITCHEN_FINKS,
        "Kitchen Finks",
        "{1}{G/W}{G/W}",
        &["Ouphe"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
    .with_ability(Ability::persist())
}
