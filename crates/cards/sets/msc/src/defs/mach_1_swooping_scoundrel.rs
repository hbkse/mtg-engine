use crate::ids::MACH_1_SWOOPING_SCOUNDREL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// MACH-1, Swooping Scoundrel: Flying
// When MACH-1 enters and whenever you gain life, surveil 1. This ability triggers only once each turn. (To surveil 1, look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MACH_1_SWOOPING_SCOUNDREL,
        "MACH-1, Swooping Scoundrel",
        "{1}{B}",
        &["Human", "Villain"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::gains_life(Who::You, false),
            ]),
            vec![],
            Effect::surveil(1),
        )
        .with_text("When MACH-1 enters and whenever you gain life, surveil 1. This ability triggers only once each turn."),
    )
}
