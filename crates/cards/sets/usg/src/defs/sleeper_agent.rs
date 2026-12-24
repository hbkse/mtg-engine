use crate::ids::SLEEPER_AGENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sleeper Agent: When this creature enters, target opponent gains control of it.
// At the beginning of your upkeep, this creature deals 2 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLEEPER_AGENT,
        "Sleeper Agent",
        "{B}",
        &["Phyrexian", "Minion"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            // Rule 400.7: only the creature still on the battlefield.
            Effect::GainControl {
                what: Objects::Matching(ObjectFilter::attached_self()),
                player: PlayerRef::Target(0),
                until_end_of_turn: false,
            },
        )
        .with_text("When this creature enters, target opponent gains control of it."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("At the beginning of your upkeep, this creature deals 2 damage to you."),
    )
}
