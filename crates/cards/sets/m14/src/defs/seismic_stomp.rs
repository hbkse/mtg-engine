use crate::ids::SEISMIC_STOMP;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Seismic Stomp: Creatures without flying can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEISMIC_STOMP, "Seismic Stomp", "{1}{R}").spell(
        vec![],
        // Rule 611.2c: it changes the rules rather than characteristics, so
        // it covers every creature without flying this turn, whenever it has
        // no flying (not only those there as it resolved).
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().without_keyword(Flying),
            restriction: Restriction::CantBlock,
        })]),
    )
}
