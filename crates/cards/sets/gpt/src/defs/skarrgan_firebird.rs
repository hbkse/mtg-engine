use crate::helpers::*;
use crate::ids::SKARRGAN_FIREBIRD;
use mtg_engine_core::ability::{Ability, Keyword, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};

// Skarrgan Firebird: Bloodthirst 3 (If an opponent was dealt damage this turn, this creature enters with three +1/+1 counters on it.)
// Flying
// {R}{R}{R}: Return this card from your graveyard to your hand. Activate only if an opponent was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKARRGAN_FIREBIRD,
        "Skarrgan Firebird",
        "{4}{R}{R}",
        &["Phoenix"],
        3,
        3,
    )
    .with_ability(Ability::bloodthirst(3))
    .with_keywords(&[Keyword::Flying])
    .with_ability(graveyard_ability(
        vec![mana("{R}{R}{R}")],
        Effect::ReturnToHand(Objects::This),
        Some(Condition::Happened {
            event: EventFilter::player_dealt_damage(Who::Opponent, None),
            window: Window::ThisTurn,
        }),
        "{R}{R}{R}: Return this card from your graveyard to your hand. Activate only if an opponent was dealt damage this turn.",
    ))
}
