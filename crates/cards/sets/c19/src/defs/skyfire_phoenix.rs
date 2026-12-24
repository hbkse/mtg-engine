use crate::ids::SKYFIRE_PHOENIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skyfire Phoenix: Flying, haste
// When you cast your commander, return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYFIRE_PHOENIX, "Skyfire Phoenix", "{2}{R}{R}", &["Phoenix"], 3, 3)
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    // Rule 113.6k: it functions from the graveyard.
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::you_cast(ObjectFilter::spell().commander().you_own()),
            None,
            vec![],
            Effect::put_onto_battlefield(Objects::This),
        )
        .with_text("When you cast your commander, return this card from your graveyard to the battlefield."),
    )
}
