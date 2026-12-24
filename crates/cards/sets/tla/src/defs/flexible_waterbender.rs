use crate::ids::FLEXIBLE_WATERBENDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Flexible Waterbender: Vigilance
// Waterbend {3}: This creature has base power and toughness 5/2 until end of turn. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLEXIBLE_WATERBENDER,
        "Flexible Waterbender",
        "{3}{U}",
        &["Human", "Warrior", "Ally"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::waterbend("{3}")],
            vec![],
            Effect::set_base_power_toughness(
                Objects::This,
                Amount::Fixed(5),
                Amount::Fixed(2),
                true,
            ),
        )
        .with_text(
            "Waterbend {3}: This creature has base power and toughness 5/2 until end of turn.",
        ),
    )
}
