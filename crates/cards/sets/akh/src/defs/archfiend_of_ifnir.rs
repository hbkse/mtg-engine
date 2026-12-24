use crate::helpers::*;
use crate::ids::ARCHFIEND_OF_IFNIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Archfiend of Ifnir: Flying
// Whenever you cycle or discard another card, put a -1/-1 counter on each creature your opponents control.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCHFIEND_OF_IFNIR, "Archfiend of Ifnir", "{3}{B}{B}", &["Demon"], 5, 4).with_keywords(&[Keyword::Flying]).with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![],
            put_counters(Objects::Matching(opponents_creature()), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("Whenever you cycle or discard another card, put a -1/-1 counter on each creature your opponents control."),
    ).with_ability(Ability::cycling("{2}"))
}
