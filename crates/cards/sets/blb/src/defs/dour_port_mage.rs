use crate::helpers::*;
use crate::ids::DOUR_PORT_MAGE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// Dour Port-Mage: Whenever one or more other creatures you control leave the battlefield without dying, draw a card.
// {1}{U}, {T}: Return another target creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOUR_PORT_MAGE,
        "Dour Port-Mage",
        "{1}{U}",
        &["Frog", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            // Rules 700.4 / 603.2c: one trigger for creatures leaving at
            // the same time, whatever zones they went to.
            Trigger::OneOrMore(EventFilter::leaves_battlefield_without_dying(
                creatures_you_control().other(),
            )),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more other creatures you control leave the battlefield without dying, draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{1}{U}, {T}: Return another target creature you control to its owner's hand."),
    )
}
