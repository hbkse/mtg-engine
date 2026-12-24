use crate::helpers::{land_you_control, mana};
use crate::ids::BITTER_WORK;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Bitter Work: Whenever you attack a player with one or more creatures with power 4 or greater, draw a card.
// Exhaust — {4}: Earthbend 4. Activate only during your turn. (Target land you control becomes a 0/0 creature with haste that's still a land. Put four +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped. Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    let exhaust = match Ability::exhaust(
        vec![mana("{4}")],
        vec![land_you_control()],
        Effect::earthbend(0, 4),
        false,
    ) {
        Ability::Activated(a) => Ability::Activated(ActivatedAbility {
            condition: Some(Condition::YourTurn),
            ..a
        }),
        _ => unreachable!("exhaust is an activated ability"),
    };
    CardDefinition::enchantment(BITTER_WORK, "Bitter Work", "{1}{R}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Attacked).object(
                        ObjectFilter::creature()
                            .you_control()
                            .min_power(4)
                            .attacking_player(ControllerFilter::Any),
                    ),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you attack a player with one or more creatures with power 4 or greater, draw a card."),
        )
        .with_ability(
            exhaust.with_text("Exhaust — {4}: Earthbend 4. Activate only during your turn."),
        )
}
