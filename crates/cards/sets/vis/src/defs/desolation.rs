use crate::ids::DESOLATION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Desolation: At the beginning of each end step, each player who tapped a land for mana this turn sacrifices a land of their choice. This enchantment deals 2 damage to each player who sacrificed a Plains this way.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DESOLATION, "Desolation", "{1}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::seq(vec![
                // Rule 101.4: sacrificed at once, by those who did.
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachPlayer,
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    count: Amount::IfElse {
                        condition: Box::new(Condition::happened_this_turn(
                            EventFilter::new(EventKind::AbilityActivated)
                                .source(
                                    ObjectFilter::in_zone(FilterZone::Any)
                                        .with_type(CardType::Land),
                                )
                                .with(EventPredicate::ManaAbility)
                                .with(EventPredicate::TapInCost(true))
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        )),
                        then: Box::new(Amount::Fixed(1)),
                        otherwise: Box::new(Amount::Fixed(0)),
                    },
                },
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::Sacrificed)
                                .object(ObjectFilter::permanent().subtype("Plains"))
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisResolution,
                        },
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::ThatPlayer),
                            amount: Amount::Fixed(2),
                        },
                    )),
                },
            ]),
        )
        .with_text("At the beginning of each end step, each player who tapped a land for mana this turn sacrifices a land of their choice. This enchantment deals 2 damage to each player who sacrificed a Plains this way."),
    )
}
