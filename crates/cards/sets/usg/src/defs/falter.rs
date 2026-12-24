use crate::ids::FALTER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Falter: Creatures without flying can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FALTER, "Falter", "{1}{R}")
        // Rule 611.2c: a rule for the turn, covering creatures that arrive later.
        .spell(
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature().without_keyword(Keyword::Flying),
                restriction: Restriction::CantBlock,
            })]),
        )
}
