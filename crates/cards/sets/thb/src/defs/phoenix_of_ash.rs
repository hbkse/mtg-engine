use crate::helpers::*;
use crate::ids::PHOENIX_OF_ASH;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Phoenix of Ash: Flying, haste
// {2}{R}: This creature gets +2/+0 until end of turn.
// Escape—{2}{R}{R}, Exile three other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
// This creature escapes with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHOENIX_OF_ASH,
        "Phoenix of Ash",
        "{1}{R}{R}",
        &["Phoenix"],
        2,
        2,
    )
    .with_keywords(&[Flying, Haste])
    .with_ability(
        Ability::activated(vec![mana("{2}{R}")], vec![], Effect::pump_self(2, 0))
            .with_text("{2}{R}: This creature gets +2/+0 until end of turn."),
    )
    .with_ability(Ability::escape("{2}{R}{R}", 3))
    .with_ability(Ability::escapes_with_counters(
        CounterKind::PlusOnePlusOne,
        1,
    ))
}
