use crate::helpers::*;
use crate::ids::KINDRED_DISCOVERY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Kindred Discovery: As this enchantment enters, choose a creature type.
// Whenever a creature you control of the chosen type enters or attacks, draw a card.
pub fn card() -> CardDefinition {
    let yours = || creatures_you_control().chosen_type();
    CardDefinition::enchantment(KINDRED_DISCOVERY, "Kindred Discovery", "{3}{U}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::enters(yours()), Trigger::attacks(yours())]),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a creature you control of the chosen type enters or attacks, draw a card."),
        )
}
