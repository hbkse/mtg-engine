use crate::helpers::*;
use crate::ids::HEART_SHAPED_HERB;
use mtg_engine_core::ability::{Ability, Cost, PreventionAmount, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Heart-Shaped Herb: If a source an opponent controls would deal damage to you, prevent 1 of that damage.
// {2}, {T}, Sacrifice this artifact: You may sacrifice a creature. If you do, return that card to the battlefield under its owner's control with three +1/+1 counters on it and you become the monarch.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HEART_SHAPED_HERB, "Heart-Shaped Herb", "{4}")
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: Some(Who::You),
            from: Some(ObjectFilter::in_zone(FilterZone::Any).opponent_controls()),
            amount: PreventionAmount::N(Amount::Fixed(1)),
            then: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::Optional {
                        effect: Box::new(Effect::PlayerSacrifices {
                            player: PlayerRef::Controller,
                            filter: ObjectFilter::creature(),
                            count: Amount::Fixed(1),
                        }),
                    }
                    .named("sacrificed"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("sacrificed"),
                            n: 1,
                        },
                        Effect::seq(vec![
                            Effect::PutOntoBattlefield {
                                what: Objects::named("sacrificed"),
                                owner_controls: true,
                                under: None,
                                attached_to: None,
                                tapped: false,
                                counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(3))],
                            },
                            Effect::become_monarch(PlayerRef::Controller),
                        ]),
                    ),
                ]),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: You may sacrifice a creature. If you do, return that card to the battlefield under its owner's control with three +1/+1 counters on it and you become the monarch."),
        )
}
