use crate::helpers::*;
use crate::ids::RAMPAGING_BRONTODON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rampaging Brontodon: Trample
// Whenever this creature attacks, it gets +1/+1 until end of turn for each land you control.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(
        RAMPAGING_BRONTODON,
        "Rampaging Brontodon",
        "{5}{G}{G}",
        &["Dinosaur"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: lands(),
            toughness: lands(),
        })
        .with_text("Whenever this creature attacks, it gets +1/+1 until end of turn for each land you control."),
    )
}
