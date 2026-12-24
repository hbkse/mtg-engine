use crate::helpers::*;
use crate::ids::RAILWAY_BRAWLER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;

// Railway Brawler: Reach, trample
// Whenever another creature you control enters, put X +1/+1 counters on it, where X is its power.
// Plot {3}{G} (You may pay {3}{G} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAILWAY_BRAWLER,
        "Railway Brawler",
        "{3}{G}{G}",
        &["Rhino", "Warrior"],
        5,
        5,
    )
    .with_keywords(&[Reach, Trample])
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            Effect::PutCounters {
                on: Objects::Triggering,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever another creature you control enters, put X +1/+1 counters on it, where X is its power."),
    )
    .with_ability(Ability::plot("{3}{G}"))
}
