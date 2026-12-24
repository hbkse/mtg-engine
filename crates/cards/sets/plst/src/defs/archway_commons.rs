use crate::helpers::*;
use crate::ids::ARCHWAY_COMMONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Archway Commons: This land enters tapped.
// When this land enters, sacrifice it unless you pay {1}.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(ARCHWAY_COMMONS, "Archway Commons")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            })
            .with_text("When this land enters, sacrifice it unless you pay {1}."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
