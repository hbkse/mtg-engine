use crate::ids::FANGREN_MARAUDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fangren Marauder: Whenever an artifact is put into a graveyard from the battlefield, you may gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANGREN_MARAUDER,
        "Fangren Marauder",
        "{5}{G}",
        &["Beast"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().with_type(CardType::Artifact),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(5)),
            },
        )
        .with_text("Whenever an artifact is put into a graveyard from the battlefield, you may gain 5 life."),
    )
}
