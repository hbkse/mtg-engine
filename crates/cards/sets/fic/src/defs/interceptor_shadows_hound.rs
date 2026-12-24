use crate::helpers::*;
use crate::ids::INTERCEPTOR_SHADOWS_HOUND;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Interceptor, Shadow's Hound: Menace
// Assassins you control have menace.
// Whenever you attack with one or more legendary creatures, you may pay {2}{B}. If you do, return this card from your graveyard to the battlefield tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INTERCEPTOR_SHADOWS_HOUND, "Interceptor, Shadow's Hound", "{2}{B}{B}", &["Dog"], 4, 3)
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Assassin").you_control(),
        Keyword::Menace,
    ))
    .with_ability(
        // Rule 113.6k: it works from the graveyard.
        Ability::triggered_from_graveyard(
            Trigger::attack_with(
                Who::You,
                ObjectFilter::creature().supertype(Supertype::Legendary),
                1,
            ),
            None,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    }
                    .named("entered"),
                    // Rule 508.4: it enters attacking, never "attacked".
                    Effect::PutIntoCombatAttacking(Objects::named("entered")),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever you attack with one or more legendary creatures, you may pay {2}{B}. If you do, return this card from your graveyard to the battlefield tapped and attacking."),
    )
}
