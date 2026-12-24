use crate::helpers::*;
use crate::ids::ETERNAL_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::*;

// Eternal Dragon: Flying
// {3}{W}{W}: Return this card from your graveyard to your hand. Activate only during your upkeep.
// Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETERNAL_DRAGON,
        "Eternal Dragon",
        "{5}{W}{W}",
        &["Dragon", "Spirit"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(graveyard_ability(
        vec![mana("{3}{W}{W}")],
        Effect::ReturnToHand(Objects::This),
        Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::DuringStep(Step::Upkeep),
        ])),
        "{3}{W}{W}: Return this card from your graveyard to your hand. Activate only during your upkeep.",
    ))
    .with_ability(Ability::typecycling("Plains", "{2}"))
}
