use crate::helpers::*;
use crate::ids::CRAZED_ARMODON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Crazed Armodon: {G}: This creature gets +3/+0 and gains trample until end of turn. Destroy this creature at the beginning of the next end step. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAZED_ARMODON,
        "Crazed Armodon",
        "{2}{G}{G}",
        &["Elephant"],
        3,
        3,
    )
    .with_ability(
        Ability::activated_once_per_turn(
            vec![mana("{G}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(3, 0),
                Effect::gain_keyword(Objects::This, Keyword::Trample),
                at_next_end_step(Effect::Destroy(Objects::This)),
            ]),
        )
        .with_text("{G}: This creature gets +3/+0 and gains trample until end of turn. Destroy this creature at the beginning of the next end step. Activate only once each turn."),
    )
}
