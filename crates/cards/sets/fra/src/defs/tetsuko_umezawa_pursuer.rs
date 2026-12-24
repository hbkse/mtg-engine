use crate::ids::TETSUKO_UMEZAWA_PURSUER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Tetsuko Umezawa, Pursuer: Double strike. Prowess. Whenever a creature an opponent controls with power or toughness 1 or less blocks, Tetsuko Umezawa deals 1 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TETSUKO_UMEZAWA_PURSUER,
        "Tetsuko Umezawa, Pursuer",
        "{3}{R}",
        &["Human", "Mercenary"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[DoubleStrike])
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::creature().opponent_controls().any_of(vec![
                    ObjectFilter::creature().max_power(1),
                    ObjectFilter::creature().max_toughness(1),
                ]),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature an opponent controls with power or toughness 1 or less blocks, Tetsuko Umezawa deals 1 damage to that creature's controller."),
    )
}
