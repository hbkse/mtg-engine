use crate::ids::ROWAN_SCION_OF_WAR;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Rowan, Scion of War: Menace
// {T}: Spells you cast this turn that are black and/or red cost {X} less to cast, where X is the amount of life you lost this turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROWAN_SCION_OF_WAR,
        "Rowan, Scion of War",
        "{1}{B}{R}",
        &["Human", "Wizard"],
        4,
        2,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CostReductionBy {
                    spells: ObjectFilter::spell().color(Color::Black).color(Color::Red),
                    amount: Amount::SumEvents {
                        event: EventFilter::life_lost(Who::You),
                        window: Window::ThisTurn,
                    },
                })]),
        )
        .with_text("{T}: Spells you cast this turn that are black and/or red cost {X} less to cast, where X is the amount of life you lost this turn. Activate only as a sorcery."),
    )
}
