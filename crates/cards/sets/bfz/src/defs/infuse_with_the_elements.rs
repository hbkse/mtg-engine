use crate::helpers::*;
use crate::ids::INFUSE_WITH_THE_ELEMENTS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Infuse with the Elements: Converge — Put X +1/+1 counters on target creature, where X is the number of colors of mana spent to cast this spell. That creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        INFUSE_WITH_THE_ELEMENTS,
        "Infuse with the Elements",
        "{3}{G}",
    )
    .spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: colors_spent(),
            },
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        ]),
    )
}
