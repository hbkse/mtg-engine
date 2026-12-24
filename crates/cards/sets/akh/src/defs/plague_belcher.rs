use crate::helpers::*;
use crate::ids::PLAGUE_BELCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Plague Belcher: Menace
// When this creature enters, put two -1/-1 counters on target creature you control.
// Whenever another Zombie you control dies, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLAGUE_BELCHER,
        "Plague Belcher",
        "{2}{B}",
        &["Zombie", "Beast"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 2),
        )
        .with_text(
            "When this creature enters, put two -1/-1 counters on target creature you control.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent()
                    .subtype("Zombie")
                    .you_control()
                    .other(),
            ),
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever another Zombie you control dies, each opponent loses 1 life."),
    )
}
