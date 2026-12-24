use crate::ids::GIDEON_THE_OATHLESS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost, That};
use mtg_engine_core::target::ObjectFilter;

// Gideon the Oathless: Ward—Discard a card. Whenever a creature an opponent controls enters, Gideon deals 1 damage to that player. Whenever an opponent activates a loyalty ability, Gideon deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIDEON_THE_OATHLESS,
        "Gideon the Oathless",
        "{2}{B}",
        &["Human", "Mercenary"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::ward_with(
        ResolutionCost::Discard { count: 1 },
        "Discard a card.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().opponent_controls()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature an opponent controls enters, Gideon deals 1 damage to that player."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::activates_ability(Who::Opponent, true),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever an opponent activates a loyalty ability, Gideon deals 1 damage to that player."),
    )
}
