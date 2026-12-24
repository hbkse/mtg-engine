use crate::ids::SCYTHE_TIGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Scythe Tiger: Shroud (This creature can't be the target of spells or abilities.)
// When this creature enters, sacrifice it unless you sacrifice a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCYTHE_TIGER, "Scythe Tiger", "{G}", &["Cat"], 3, 2)
        .with_keywords(&[Keyword::Shroud])
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                },
                then: None,
                otherwise: Some(Box::new(Effect::Sacrifice {
                    what: Objects::This,
                    player: None,
                })),
            })
            .with_text("When this creature enters, sacrifice it unless you sacrifice a land."),
        )
}
