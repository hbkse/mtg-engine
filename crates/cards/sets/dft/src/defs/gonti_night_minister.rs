use crate::helpers::*;
use crate::ids::GONTI_NIGHT_MINISTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Gonti, Night Minister: Whenever a player casts a spell they don't own, that player creates a Treasure token.
// Whenever a creature deals combat damage to one of your opponents, its controller looks at the top card of that opponent's library and exiles it face down. They may play that card for as long as it remains exiled. Mana of any type can be spent to cast a spell this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GONTI_NIGHT_MINISTER,
        "Gonti, Night Minister",
        "{2}{B}{B}",
        &["Aetherborn", "Rogue"],
        3,
        4,
    )
    .legendary()
    // With two players, a spell its caster doesn't own is one you cast
    // that an opponent owns, or one an opponent casts that you own.
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::casts(Who::You, ObjectFilter::spell().owned_by(mtg_engine_core::target::ControllerFilter::Opponent)),
                Trigger::casts(Who::Opponent, ObjectFilter::spell().you_own()),
            ]),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Triggering,
                token: Box::new(token("dft", token_ids::TREASURE)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("Whenever a player casts a spell they don't own, that player creates a Treasure token."),
    )
    // Two players: a creature dealing combat damage to your opponent is
    // yours, so "its controller" is you.
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::creature(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::seq(vec![
                Effect::ExileFaceDown(Objects::TopOfLibrary {
                    of: PlayerRef::Triggering,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        any_mana: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever a creature deals combat damage to one of your opponents, its controller looks at the top card of that opponent's library and exiles it face down. They may play that card for as long as it remains exiled. Mana of any type can be spent to cast a spell this way."),
    )
}
