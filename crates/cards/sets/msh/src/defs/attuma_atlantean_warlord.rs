use crate::ids::ATTUMA_ATLANTEAN_WARLORD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Attuma, Atlantean Warlord: Other Merfolk you control get +1/+1.
// Whenever one or more Merfolk you control attack a player, draw a card.
pub fn card() -> CardDefinition {
    let merfolk = || ObjectFilter::permanent().subtype("Merfolk").you_control();
    CardDefinition::creature(
        ATTUMA_ATLANTEAN_WARLORD,
        "Attuma, Atlantean Warlord",
        "{2}{U}{U}",
        &["Merfolk", "Warrior", "Villain"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::anthem(merfolk().other(), 1, 1))
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked)
                    .object(merfolk().attacking_player(ControllerFilter::Any)),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more Merfolk you control attack a player, draw a card."),
    )
}
