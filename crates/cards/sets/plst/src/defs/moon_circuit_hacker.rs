use crate::ids::MOON_CIRCUIT_HACKER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Moon-Circuit Hacker: Ninjutsu {U} ({U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card unless this creature entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOON_CIRCUIT_HACKER,
        "Moon-Circuit Hacker",
        "{1}{U}",
        &["Human", "Ninja"],
        2,
        1,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::ninjutsu("{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::draw(1),
                    Effect::when(
                        Condition::All(vec![
                            Condition::Happened {
                                event: EventFilter::drew(Who::You),
                                window: Window::ThisResolution,
                            },
                            Condition::Not(Box::new(Condition::Matches {
                                what: Objects::This,
                                filter: ObjectFilter::attached_self().entered_zone_this_turn(),
                            })),
                        ]),
                        Effect::Discard {
                            player: PlayerRef::Controller,
                            count: Some(Amount::Fixed(1)),
                        },
                    ),
                ])),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card unless this creature entered this turn."),
    )
}
