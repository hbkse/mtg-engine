use crate::ids::HELLS_THUNDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Hell's Thunder: Flying, haste
// At the beginning of the end step, sacrifice this creature.
// Unearth {4}{R} ({4}{R}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELLS_THUNDER,
        "Hell's Thunder",
        "{1}{R}{R}",
        &["Elemental"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::sacrifice(mtg_engine_core::effect::Objects::This),
        )
        .with_text("At the beginning of the end step, sacrifice this creature."),
    )
    .with_ability(Ability::unearth("{4}{R}"))
}
