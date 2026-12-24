use crate::helpers::*;
use crate::ids::KNIGHT_OF_DAWNS_LIGHT;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Knight of Dawn's Light: First strike
// If you would gain life, you gain that much life plus 1 instead.
// {1}{W}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_DAWNS_LIGHT,
        "Knight of Dawn's Light",
        "{1}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::life_gained(Who::You),
        instead: Instead::Plus(Amount::Fixed(1)),
    }))
    .with_ability(
        Ability::activated(vec![mana("{1}{W}")], vec![], Effect::pump_self(1, 1))
            .with_text("{1}{W}: This creature gets +1/+1 until end of turn."),
    )
}
