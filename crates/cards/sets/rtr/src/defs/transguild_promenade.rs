use crate::helpers::*;
use crate::ids::TRANSGUILD_PROMENADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Transguild Promenade: This land enters tapped.
// When this land enters, sacrifice it unless you pay {1}.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(TRANSGUILD_PROMENADE, "Transguild Promenade")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::Sacrifice {
                    what: Objects::This,
                    player: None,
                })),
            })
            .with_text("When this land enters, sacrifice it unless you pay {1}."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
