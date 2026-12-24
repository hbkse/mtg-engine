use crate::helpers::*;
use crate::ids::FLOWSTONE_KAVU;
use mtg_engine_core::ability::{Ability, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flowstone Kavu: Menace (This creature can't be blocked except by two or more creatures.)
// {R}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLOWSTONE_KAVU, "Flowstone Kavu", "{2}{R}", &["Kavu"], 2, 3)
        .with_keywords(&[Menace])
        .with_ability(
            Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, -1))
                .with_text("{R}: This creature gets +1/-1 until end of turn."),
        )
}
