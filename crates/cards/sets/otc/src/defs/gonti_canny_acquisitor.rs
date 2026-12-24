use crate::helpers::*;
use crate::ids::GONTI_CANNY_ACQUISITOR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Gonti, Canny Acquisitor: Spells you cast but don't own cost {1} less to cast.
// Whenever one or more creatures you control deal combat damage to a player, look at the top card of that player's library, then exile it face down. You may play that card for as long as it remains exiled, and mana of any type can be spent to cast that spell.
pub fn card() -> CardDefinition {
    let top_card = || Objects::TopOfLibrary {
        of: PlayerRef::Triggering,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        GONTI_CANNY_ACQUISITOR,
        "Gonti, Canny Acquisitor",
        "{2}{B}{G}{U}",
        &["Aetherborn", "Rogue"],
        5,
        5,
    )
    .legendary()
    // With two players, a spell you don't own is an opponent's.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::in_zone(FilterZone::Any).owned_by(ControllerFilter::Opponent),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for the damage dealt together.
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control()),
            ),
            vec![],
            Effect::seq(vec![
                Effect::LookAt {
                    what: top_card(),
                    player: PlayerRef::Controller,
                },
                Effect::ExileFaceDown(top_card()).named("exiled"),
                // Ruling: you may look at it, even once Gonti has left the
                // battlefield.
                Effect::MayLookWhileExiled {
                    what: Objects::named("exiled"),
                    player: PlayerRef::Controller,
                },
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
        .with_text("Whenever one or more creatures you control deal combat damage to a player, look at the top card of that player's library, then exile it face down. You may play that card for as long as it remains exiled, and mana of any type can be spent to cast that spell."),
    )
}
