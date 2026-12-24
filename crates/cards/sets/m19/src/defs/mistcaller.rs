use crate::ids::MISTCALLER;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mistcaller: Sacrifice this creature: Until end of turn, if a nontoken creature would enter and it wasn't cast, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTCALLER,
        "Mistcaller",
        "{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::Enters {
                    what: ObjectFilter::creature().token(false).not_cast(),
                },
                instead: Instead::Exile,
            })]),
        )
        .with_text("Sacrifice this creature: Until end of turn, if a nontoken creature would enter and it wasn't cast, exile it instead."),
    )
}
