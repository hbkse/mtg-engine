use crate::ids::MOLD_DEMON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Mold Demon: When this creature enters, sacrifice it unless you sacrifice two Swamps.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLD_DEMON,
        "Mold Demon",
        "{5}{B}{B}",
        &["Fungus", "Demon"],
        6,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::SacrificeSeveral {
                    filter: ObjectFilter::permanent().subtype("Swamp").you_control(),
                    count: 2,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("When this creature enters, sacrifice it unless you sacrifice two Swamps."),
    )
}
