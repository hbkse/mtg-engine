use crate::helpers::*;
use crate::ids::KELDON_FIREBOMBERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Keldon Firebombers: When this creature enters, each player sacrifices all lands they control except for three.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(KELDON_FIREBOMBERS, "Keldon Firebombers", "{3}{R}{R}", &["Human", "Soldier"], 3, 3).with_ability(
        // Rule 101.4: each player chooses in turn order, then all are
        // sacrificed at once.
        Ability::when_enters(Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: lands(),
            count: Amount::Plus(Box::new(count(lands().controlled_by_that_player())), -3),
        })
        .with_text("When this creature enters, each player sacrifices all lands they control except for three."),
    )
}
