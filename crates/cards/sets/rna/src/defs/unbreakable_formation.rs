use crate::helpers::*;
use crate::ids::UNBREAKABLE_FORMATION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Unbreakable Formation: Creatures you control gain indestructible until end of turn.
// Addendum — If you cast this spell during your main phase, put a +1/+1 counter on each of those creatures and they gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    let those = || Objects::Matching(creatures_you_control());
    CardDefinition::instant(UNBREAKABLE_FORMATION, "Unbreakable Formation", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_keyword(those(), Keyword::Indestructible),
            Effect::when(
                addendum(),
                Effect::seq(vec![
                    plus_one_counter_on(those()),
                    Effect::gain_keyword(those(), Keyword::Vigilance),
                ]),
            ),
        ]),
    )
}
