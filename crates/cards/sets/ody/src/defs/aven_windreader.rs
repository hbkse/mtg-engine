use crate::helpers::*;
use crate::ids::AVEN_WINDREADER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Aven Windreader: Flying (This creature can't be blocked except by creatures with flying or reach.)
// {1}{U}: Target player reveals the top card of their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_WINDREADER,
        "Aven Windreader",
        "{3}{U}{U}",
        &["Bird", "Soldier", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 701.20a: revealing shows the card to every player.
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::player()],
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Target(0),
                count: Box::new(Amount::Fixed(1)),
            }),
        )
        .with_text("{1}{U}: Target player reveals the top card of their library."),
    )
}
