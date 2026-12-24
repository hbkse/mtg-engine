use crate::ids::RUNIC_ARMASAUR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Runic Armasaur: Whenever an opponent activates an ability of a creature or land that isn't a mana ability, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUNIC_ARMASAUR,
        "Runic Armasaur",
        "{1}{G}{G}",
        &["Dinosaur"],
        2,
        5,
    )
    .with_ability(
        // Rule 602.2a: activating an ability; mana abilities (605) record
        // no activation event.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::Opponent)
                    .source(
                        ObjectFilter::permanent()
                            .any_type(&[CardType::Creature, CardType::Land]),
                    ),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever an opponent activates an ability of a creature or land that isn't a mana ability, you may draw a card."),
    )
}
