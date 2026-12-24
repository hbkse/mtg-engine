use crate::helpers::*;
use crate::ids::LIESA_SHROUD_OF_DUSK;
use mtg_engine_core::ability::{Ability, CommanderText, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Liesa, Shroud of Dusk: Rather than pay {2} for each previous time you've cast this spell from the command zone this game, pay 2 life that many times.
// Flying, lifelink
// Whenever a player casts a spell, they lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIESA_SHROUD_OF_DUSK,
        "Liesa, Shroud of Dusk",
        "{2}{W}{W}{B}",
        &["Angel"],
        5,
        5,
    )
    .legendary()
    // Rule 903.8: only a commander's spell has that additional cost.
    .with_ability(Ability::Static(StaticAbility::IfCommander(
        CommanderText::TaxPaidWithLife,
    )))
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell()),
            vec![],
            lose(2, PlayerRef::Triggering),
        )
        .with_text("Whenever a player casts a spell, they lose 2 life."),
    )
}
