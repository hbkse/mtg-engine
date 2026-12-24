use crate::helpers::*;
use crate::ids::STANGG_ECHO_WARRIOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Stangg, Echo Warrior: Whenever Stangg attacks, create Stangg Twin, a legendary 3/4 red and green Human Warrior creature token. It enters tapped and attacking. For each Aura and Equipment attached to Stangg, create a token that's a copy of it attached to Stangg Twin. Sacrifice all tokens created this way at the beginning of the next end step.
pub fn card() -> CardDefinition {
    // Rule 608.2h: once Stangg has left, those that were attached to it.
    let attached = || {
        ObjectFilter::permanent()
            .any_of(vec![
                ObjectFilter::permanent().subtype("Aura"),
                ObjectFilter::permanent().subtype("Equipment"),
            ])
            .any_of(vec![
                ObjectFilter::permanent().attached_to_this(),
                ObjectFilter::permanent().was_attached_to_this(),
            ])
    };
    CardDefinition::creature(STANGG_ECHO_WARRIOR, "Stangg, Echo Warrior", "{2}{R}{G}", &["Human", "Warrior"], 3, 4)
        .legendary()
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("dmu", token_ids::STANGG_TWIN)),
                    count: Amount::Fixed(1),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                }
                .named("twin"),
                // Rule 508.4: never declared as an attacker.
                Effect::PutIntoCombatAttacking(Objects::named("twin")),
                Effect::CreateTokenCopies {
                    of: Objects::Matching(attached()),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions::default(),
                    tapped: false,
                    attached_to: Some(Objects::named("twin")),
                }
                .named("copies"),
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::seq(vec![
                        Effect::sacrifice(Objects::named("twin")),
                        Effect::sacrifice(Objects::named("copies")),
                    ]),
                ),
            ]))
            .with_text("Whenever Stangg attacks, create Stangg Twin, a legendary 3/4 red and green Human Warrior creature token. It enters tapped and attacking. For each Aura and Equipment attached to Stangg, create a token that's a copy of it attached to Stangg Twin. Sacrifice all tokens created this way at the beginning of the next end step."),
        )
}
