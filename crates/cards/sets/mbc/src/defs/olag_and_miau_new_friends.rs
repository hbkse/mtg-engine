use crate::helpers::*;
use crate::ids::OLAG_AND_MIAU_NEW_FRIENDS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Olag and Miau, New Friends: Whenever another Zombie you control enters, put a +1/+1 counter on target Cat you control.
// Whenever another Cat you control enters, put a +1/+1 counter on target Zombie you control.
// At the beginning of your end step, each opponent loses life equal to the number of tapped Cats and/or Zombies you control.
pub fn card() -> CardDefinition {
    let yours = |t: &str| ObjectFilter::permanent().subtype(t).you_control();
    let befriends = |entering: &str, target: &str, text: &str| {
        Ability::triggered(
            Trigger::enters(yours(entering).other()),
            vec![TargetSpec::object(yours(target))],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text(text)
    };
    CardDefinition::creature(
        OLAG_AND_MIAU_NEW_FRIENDS,
        "Olag and Miau, New Friends",
        "{W}{B}{G}",
        &["Zombie", "Cat"],
        3,
        3,
    )
    .legendary()
    .with_ability(befriends(
        "Zombie",
        "Cat",
        "Whenever another Zombie you control enters, put a +1/+1 counter on target Cat you control.",
    ))
    .with_ability(befriends(
        "Cat",
        "Zombie",
        "Whenever another Cat you control enters, put a +1/+1 counter on target Zombie you control.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                // One that is both counts once.
                amount: count(
                    ObjectFilter::permanent()
                        .any_of(vec![yours("Cat"), yours("Zombie")])
                        .you_control()
                        .tapped(true),
                ),
            },
        )
        .with_text("At the beginning of your end step, each opponent loses life equal to the number of tapped Cats and/or Zombies you control."),
    )
}
