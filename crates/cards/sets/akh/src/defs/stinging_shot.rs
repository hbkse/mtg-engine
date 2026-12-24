use crate::helpers::*;
use crate::ids::STINGING_SHOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Stinging Shot: Put three -1/-1 counters on target creature with flying.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(STINGING_SHOT, "Stinging Shot", "{G}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 3),
        )
        .with_ability(Ability::cycling("{2}"))
}
