use crate::helpers::*;
use crate::ids::SUNSTREAK_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Sunstreak Phoenix: Flying
// If it's neither day nor night, it becomes day as this creature enters.
// Whenever day becomes night or night becomes day, you may pay {1}{R}. If you do, return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSTREAK_PHOENIX,
        "Sunstreak Phoenix",
        "{2}{R}{R}",
        &["Phoenix"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::becomes_day_if_neither()),
    }))
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::day_night_changes(),
            None,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::PutOntoBattlefield {
                    what: Objects::This,
                    tapped: true,
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    counters: vec![],
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever day becomes night or night becomes day, you may pay {1}{R}. If you do, return this card from your graveyard to the battlefield tapped."),
    )
}
