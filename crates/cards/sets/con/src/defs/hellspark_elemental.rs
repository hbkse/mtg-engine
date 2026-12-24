use crate::ids::HELLSPARK_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Hellspark Elemental: Trample, haste
// At the beginning of the end step, sacrifice this creature.
// Unearth {1}{R} ({1}{R}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELLSPARK_ELEMENTAL,
        "Hellspark Elemental",
        "{1}{R}",
        &["Elemental"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("At the beginning of the end step, sacrifice this creature."),
    )
    .with_ability(Ability::unearth("{1}{R}"))
}
