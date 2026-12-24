use crate::helpers::*;
use crate::ids::ANCIENT_ADAMANTOISE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ancient Adamantoise: Vigilance, ward {3}
// Damage isn't removed from this creature during cleanup steps.
// All damage that would be dealt to you and other permanents you control is dealt to this creature instead.
// When this creature dies, exile it and create ten tapped Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANCIENT_ADAMANTOISE,
        "Ancient Adamantoise",
        "{5}{G}{G}{G}",
        &["Turtle"],
        8,
        20,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::ward("{3}", 0))
    // Rule 514.2.
    .with_ability(Ability::Static(
        StaticAbility::DamageNotRemovedDuringCleanup {
            filter: ObjectFilter::attached_self(),
        },
    ))
    // Rule 614.9: to you, and to the other permanents you control.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_to_player(Who::You, None, None),
        instead: Instead::RedirectTo(ObjectFilter::attached_self()),
    }))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any),
            opponents_only: false,
            to_player: None,
            combat: None,
            to: Some(ObjectFilter::permanent().you_control().other()),
        },
        instead: Instead::RedirectTo(ObjectFilter::attached_self()),
    }))
    // `This` follows the card into the graveyard, and no further (400.7).
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            Effect::exile(Objects::This),
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("fin", token_ids::TREASURE)),
                count: Amount::Fixed(10),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        ]))
        .with_text("When this creature dies, exile it and create ten tapped Treasure tokens."),
    )
}
