use crate::helpers::*;
use crate::ids::THE_NOBLE_SERPENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// The Noble Serpent: At the beginning of your first upkeep, if The Noble Serpent is in your command zone, mill four cards.
// At the beginning of your end step, return target sea monster creature card from your graveyard to the battlefield. (Krakens, Leviathans, Octopuses, Serpents, and Whales are sea monsters.)
pub fn card() -> CardDefinition {
    let sea_monster = ["Kraken", "Leviathan", "Octopus", "Serpent", "Whale"]
        .map(|t| creature_card_in_your_graveyard().subtype(t));
    CardDefinition::creature(
        THE_NOBLE_SERPENT,
        "The Noble Serpent",
        "{5}{B}{G}{U}",
        &["Serpent", "Noble"],
        7,
        9,
    )
    .legendary()
    .with_ability(
        Ability::at_your_first_upkeep_in_command_zone(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(4),
        })
        .with_text("At the beginning of your first upkeep, if The Noble Serpent is in your command zone, mill four cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().any_of(sea_monster.to_vec()),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("At the beginning of your end step, return target sea monster creature card from your graveyard to the battlefield. (Krakens, Leviathans, Octopuses, Serpents, and Whales are sea monsters.)"),
    )
}
