use crate::helpers::*;
use crate::ids::PERSISTENT_MARSHSTALKER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Persistent Marshstalker: This creature gets +1/+0 for each other Rat you control.
// Threshold — Whenever you attack with one or more Rats, if there are seven or more cards in your graveyard, you may pay {2}{B}. If you do, return this card from your graveyard to the battlefield tapped and attacking.
pub fn card() -> CardDefinition {
    let others = || {
        count(
            ObjectFilter::permanent()
                .subtype("Rat")
                .you_control()
                .other(),
        )
    };
    CardDefinition::creature(
        PERSISTENT_MARSHSTALKER,
        "Persistent Marshstalker",
        "{1}{B}",
        &["Rat", "Berserker"],
        3,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: others(),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        // Rule 113.6k: it works from the graveyard; 603.4: an intervening
        // "if".
        Ability::triggered_from_graveyard(
            Trigger::attack_with(Who::You, ObjectFilter::permanent().subtype("Rat"), 1),
            Some(threshold()),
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
                    }.named("entered"),
                    // Rule 508.4: it enters attacking, never "attacked".
                    Effect::PutIntoCombatAttacking(Objects::named("entered")),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Threshold — Whenever you attack with one or more Rats, if there are seven or more cards in your graveyard, you may pay {2}{B}. If you do, return this card from your graveyard to the battlefield tapped and attacking."),
    )
}
