use crate::ids::SEISMIC_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Seismic Elemental: When this creature enters, creatures without flying can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEISMIC_ELEMENTAL,
        "Seismic Elemental",
        "{3}{R}{R}",
        &["Elemental"],
        4,
        4,
    )
    .with_ability(
        // Rule 611.2c: it changes the rules rather than characteristics, so
        // it covers every creature without flying this turn, whenever it has
        // no flying (not only those there as it resolved).
        Ability::when_enters(Effect::grant_player_abilities(vec![Ability::Static(
            StaticAbility::Restriction {
                filter: ObjectFilter::creature().without_keyword(Flying),
                restriction: Restriction::CantBlock,
            },
        )]))
        .with_text("When this creature enters, creatures without flying can't block this turn."),
    )
}
