use crate::helpers::creatures_you_control;
use crate::ids::MARKETWATCH_PHANTOM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Marketwatch Phantom: Whenever another creature you control with power 2 or less enters, this creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARKETWATCH_PHANTOM, "Marketwatch Phantom", "{1}{W}", &["Spirit", "Detective"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().other().max_power(2)),
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("Whenever another creature you control with power 2 or less enters, this creature gains flying until end of turn."),
        )
}
