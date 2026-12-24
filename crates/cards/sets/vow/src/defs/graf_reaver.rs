use crate::helpers::planeswalker;
use crate::ids::GRAF_REAVER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Graf Reaver: Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, destroy target planeswalker.
// At the beginning of your upkeep, this creature deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAF_REAVER,
        "Graf Reaver",
        "{1}{B}",
        &["Zombie", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::exploit())
    .with_ability(
        Ability::triggered(
            Trigger::exploits(ObjectFilter::creature()),
            vec![TargetSpec::object(planeswalker())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature exploits a creature, destroy target planeswalker."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, this creature deals 1 damage to you."),
    )
}
