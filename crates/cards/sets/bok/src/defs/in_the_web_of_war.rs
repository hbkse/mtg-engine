use crate::helpers::*;
use crate::ids::IN_THE_WEB_OF_WAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// In the Web of War: Whenever a creature you control enters, it gets +2/+0 and gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(IN_THE_WEB_OF_WAR, "In the Web of War", "{3}{R}{R}")
.with_ability(Ability::triggered(Trigger::enters(creatures_you_control()), vec![], Effect::seq(vec![
                Effect::pump(Objects::Triggering, 2, 0),
                Effect::gain_keyword(Objects::Triggering, Haste),
            ])).with_text("Whenever a creature you control enters, it gets +2/+0 and gains haste until end of turn."))
}
