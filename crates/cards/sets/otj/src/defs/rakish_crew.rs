use crate::helpers::*;
use crate::ids::RAKISH_CREW;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Rakish Crew: When this enchantment enters, create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
// Whenever an outlaw you control dies, each opponent loses 1 life and you gain 1 life. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RAKISH_CREW, "Rakish Crew", "{2}{B}")
        .with_ability(
            Ability::when_enters(create_mercenary(Amount::Fixed(1))).with_text(
                "When this enchantment enters, create a 1/1 red Mercenary creature token with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\"",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(outlaws_you_control()),
                vec![],
                drain(1),
            )
            .with_text("Whenever an outlaw you control dies, each opponent loses 1 life and you gain 1 life."),
        )
}
