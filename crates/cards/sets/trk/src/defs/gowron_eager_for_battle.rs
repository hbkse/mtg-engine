use crate::helpers::*;
use crate::ids::GOWRON_EAGER_FOR_BATTLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gowron, Eager for Battle: Whenever another creature dies, put a +1/+1 counter on Gowron.
// Sacrifice another creature: Gowron gains trample until end of turn. If you sacrificed a Klingon this way, you draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOWRON_EAGER_FOR_BATTLE,
        "Gowron, Eager for Battle",
        "{2}{B}{R}",
        &["Klingon", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever another creature dies, put a +1/+1 counter on Gowron."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(creatures_you_control().other())],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Trample),
                // The sacrificed creature as it last existed (608.2h).
                Effect::when(
                    Condition::Matches {
                        what: Objects::PaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Klingon"),
                    },
                    Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
                ),
            ]),
        )
        .with_text("Sacrifice another creature: Gowron gains trample until end of turn. If you sacrificed a Klingon this way, you draw a card and lose 1 life."),
    )
}
