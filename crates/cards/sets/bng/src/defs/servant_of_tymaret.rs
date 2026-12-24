use crate::helpers::*;
use crate::ids::SERVANT_OF_TYMARET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Servant of Tymaret: Inspired — Whenever this creature becomes untapped, each opponent loses 1 life. You gain life equal to the life lost this way.
// {2}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERVANT_OF_TYMARET,
        "Servant of Tymaret",
        "{2}{B}",
        &["Zombie"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            drain_that_much(1),
        )
        .with_text("Inspired — Whenever this creature becomes untapped, each opponent loses 1 life. You gain life equal to the life lost this way."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{2}{B}: Regenerate this creature."),
    )
}
