use crate::helpers::*;
use crate::ids::FLESH_CARVER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Flesh Carver: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// {1}{B}, Sacrifice another creature: Put two +1/+1 counters on this creature.
// When this creature dies, create an X/X black Horror creature token, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLESH_CARVER, "Flesh Carver", "{2}{B}", &["Human", "Wizard"], 2, 2)
    .with_keywords(&[Keyword::Intimidate])
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::plus_one_counters_on_self(2),
        )
        .with_text("{1}{B}, Sacrifice another creature: Put two +1/+1 counters on this creature."),
    )
    .with_ability(
        // Rule 603.10a: its power as it last existed on the battlefield.
        Ability::when_dies(Effect::sized_tokens(
            token("c14", token_ids::HORROR_X_X_BLACK),
            Amount::Fixed(1),
            Amount::Quantity {
                of: Objects::Triggering,
                what: Quantity::Power,
            },
        ))
        .with_text("When this creature dies, create an X/X black Horror creature token, where X is this creature's power."),
    )
}
