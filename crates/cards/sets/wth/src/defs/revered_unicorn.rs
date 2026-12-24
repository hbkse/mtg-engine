use crate::ids::REVERED_UNICORN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Revered Unicorn: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// When this creature leaves the battlefield, you gain life equal to the number of age counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REVERED_UNICORN,
        "Revered Unicorn",
        "{1}{W}",
        &["Unicorn"],
        2,
        3,
    )
    .with_ability(Ability::cumulative_upkeep("{1}"))
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::attached_self()),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::age_counters(),
            },
        )
        .with_text("When this creature leaves the battlefield, you gain life equal to the number of age counters on it."),
    )
}
