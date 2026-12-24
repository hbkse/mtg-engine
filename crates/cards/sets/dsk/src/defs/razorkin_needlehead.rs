use crate::helpers::*;
use crate::ids::RAZORKIN_NEEDLEHEAD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Razorkin Needlehead: This creature has first strike during your turn.
// Whenever an opponent draws a card, this creature deals 1 damage to them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZORKIN_NEEDLEHEAD,
        "Razorkin Needlehead",
        "{R}{R}",
        &["Human", "Assassin"],
        2,
        2,
    )
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::Opponent, None),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever an opponent draws a card, this creature deals 1 damage to them."),
    )
}
