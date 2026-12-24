use crate::ids::WILL_SCION_OF_PEACE;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Will, Scion of Peace: Vigilance
// {T}: Spells you cast this turn that are white and/or blue cost {X} less to cast, where X is the amount of life you gained this turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILL_SCION_OF_PEACE,
        "Will, Scion of Peace",
        "{1}{W}{U}",
        &["Human", "Wizard"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CostReductionBy {
                    spells: ObjectFilter::spell().color(Color::White).color(Color::Blue),
                    amount: Amount::SumEvents {
                        event: EventFilter::life_gained(Who::You),
                        window: Window::ThisTurn,
                    },
                })]),
        )
        .with_text("{T}: Spells you cast this turn that are white and/or blue cost {X} less to cast, where X is the amount of life you gained this turn. Activate only as a sorcery."),
    )
}
