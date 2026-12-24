use crate::ids::MAGMATIC_CHASM;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Magmatic Chasm: Creatures without flying can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAGMATIC_CHASM, "Magmatic Chasm", "{1}{R}").spell(
        vec![],
        // Rule 611.2c: a rules change for the turn, covering creatures that
        // arrive later.
        Effect::GrantPlayerAbilities {
            about: None,
            player: PlayerRef::Controller,
            abilities: vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature().without_keyword(Keyword::Flying),
                restriction: Restriction::CantBlock,
            })],
        },
    )
}
