use crate::helpers::*;
use crate::ids::KOZILEKS_SHRIEKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Kozilek's Shrieker: Devoid (This card has no color.)
// {C}: This creature gets +1/+0 and gains menace until end of turn. (It can't be blocked except by two or more creatures. {C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KOZILEKS_SHRIEKER, "Kozilek's Shrieker", "{2}{B}", &["Eldrazi", "Drone"], 3, 2)
        .devoid()
        .with_ability(
            Ability::activated(
                vec![mana("{C}")],
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(1, 0),
                    Effect::gain_keyword(Objects::This, Keyword::Menace),
                ]),
            )
            .with_text("{C}: This creature gets +1/+0 and gains menace until end of turn. (It can't be blocked except by two or more creatures. {C} represents colorless mana.)"),
        )
}
