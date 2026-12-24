use crate::ids::TENUOUS_TRUCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// Tenuous Truce: Enchant opponent
// At the beginning of enchanted opponent's end step, you and that player each draw a card.
// When you attack enchanted opponent or a planeswalker they control or when they attack you or a planeswalker you control, sacrifice this Aura.
pub fn card() -> CardDefinition {
    let attacking = |player: ControllerFilter| EventPredicate::ObjectsAtLeast {
        filter: ObjectFilter::creature().with(Predicate::AttackingPlayer {
            player,
            or_planeswalker: true,
        }),
        n: 1,
    };
    CardDefinition::aura_enchanting_player(
        TENUOUS_TRUCE,
        "Tenuous Truce",
        "{1}{W}",
        ControllerFilter::Opponent,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::End, PlayerRef::EnchantedPlayer),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::DrawCards {
                    player: PlayerRef::Triggering,
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("At the beginning of enchanted opponent's end step, you and that player each draw a card."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 508.3e: once for the declaration.
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::attacked(Who::You)
                        .with(attacking(ControllerFilter::EnchantedPlayer)),
                ),
                Trigger::On(
                    EventFilter::attacked(Who::Any)
                        .with(EventPredicate::PlayerIs(PlayerRef::EnchantedPlayer))
                        .with(attacking(ControllerFilter::You)),
                ),
            ]),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When you attack enchanted opponent or a planeswalker they control or when they attack you or a planeswalker you control, sacrifice this Aura."),
    )
}
