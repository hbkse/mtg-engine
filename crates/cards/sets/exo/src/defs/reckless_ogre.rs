use crate::ids::RECKLESS_OGRE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Reckless Ogre: Whenever this creature attacks alone, it gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RECKLESS_OGRE, "Reckless Ogre", "{3}{R}", &["Ogre"], 3, 2)
        .with_ability(
            Ability::triggered(
                Trigger::attacks_alone(ObjectFilter::attached_self()),
                vec![],
                Effect::pump_self(3, 0),
            )
            .with_text("Whenever this creature attacks alone, it gets +3/+0 until end of turn."),
        )
}
