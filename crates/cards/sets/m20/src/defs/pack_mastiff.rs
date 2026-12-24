use crate::helpers::*;
use crate::ids::PACK_MASTIFF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Pack Mastiff: {1}{R}: Each creature you control named Pack Mastiff gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PACK_MASTIFF, "Pack Mastiff", "{1}{R}", &["Dog"], 2, 2).with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            pump_all(
                creatures_you_control().named("Pack Mastiff"),
                Amount::Fixed(1),
            ),
        )
        .with_text(
            "{1}{R}: Each creature you control named Pack Mastiff gets +1/+0 until end of turn.",
        ),
    )
}
