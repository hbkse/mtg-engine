use crate::helpers::*;
use crate::ids::MONDRAK_GLORY_DOMINUS;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Mondrak, Glory Dominus: If one or more tokens would be created under your control, twice that many of those tokens are created instead.
// {1}{W/P}{W/P}, Sacrifice two other artifacts and/or creatures: Put an indestructible counter on Mondrak. ({W/P} can be paid with either {W} or 2 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONDRAK_GLORY_DOMINUS,
        "Mondrak, Glory Dominus",
        "{2}{W}{W}",
        &["Phyrexian", "Horror"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: None,
        },
        instead: Instead::Double,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{W/P}{W/P}"),
                Cost::sacrifice_permanents(artifact_or_creature().other(), 2, vec![]),
            ],
            vec![],
            put_counters(Objects::This, named("indestructible"), 1),
        )
        .with_text("{1}{W/P}{W/P}, Sacrifice two other artifacts and/or creatures: Put an indestructible counter on Mondrak."),
    )
}
