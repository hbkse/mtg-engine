use crate::helpers::*;
use crate::ids::FRENETIC_OGRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Frenetic Ogre: {R}, Discard a card at random: This creature gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FRENETIC_OGRE, "Frenetic Ogre", "{4}{R}", &["Ogre"], 2, 3)
        .with_ability(
            Ability::activated(
                vec![mana("{R}"), Cost::DiscardAtRandom],
                vec![],
                Effect::pump_self(3, 0),
            )
            .with_text(
                "{R}, Discard a card at random: This creature gets +3/+0 until end of turn.",
            ),
        )
}
