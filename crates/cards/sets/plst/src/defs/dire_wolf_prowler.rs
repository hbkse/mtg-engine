use crate::helpers::*;
use crate::ids::DIRE_WOLF_PROWLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Dire Wolf Prowler: {1}{G}: This creature gets +2/+2 and gains haste until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIRE_WOLF_PROWLER, "Dire Wolf Prowler", "{2}{G}", &["Wolf"], 2, 2)
        .with_ability(
            Ability::activated_once_per_turn(
                vec![mana("{1}{G}")],
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(2, 2),
                    Effect::gain_keyword(Objects::This, Keyword::Haste),
                ]),
            )
            .with_text("{1}{G}: This creature gets +2/+2 and gains haste until end of turn. Activate only once each turn."),
        )
}
