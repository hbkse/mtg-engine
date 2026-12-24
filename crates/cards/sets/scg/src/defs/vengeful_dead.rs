use crate::helpers::*;
use crate::ids::VENGEFUL_DEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vengeful Dead: Whenever this creature or another Zombie dies, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VENGEFUL_DEAD, "Vengeful Dead", "{3}{B}", &["Zombie"], 3, 2)
        .with_ability(
            Ability::triggered(
                Trigger::dies(
                    ObjectFilter::permanent()
                        .any_of(vec![ObjectFilter::attached_self(), of_type("Zombie")]),
                ),
                vec![],
                lose(1, PlayerRef::EachOpponent),
            )
            .with_text(
                "Whenever this creature or another Zombie dies, each opponent loses 1 life.",
            ),
        )
}
