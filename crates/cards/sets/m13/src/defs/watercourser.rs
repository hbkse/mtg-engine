use crate::helpers::*;
use crate::ids::WATERCOURSER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Watercourser: {U}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WATERCOURSER, "Watercourser", "{2}{U}", &["Elemental"], 2, 3)
        .with_ability(
            Ability::activated(vec![mana("{U}")], vec![], Effect::pump_self(1, -1))
                .with_text("{U}: This creature gets +1/-1 until end of turn."),
        )
}
