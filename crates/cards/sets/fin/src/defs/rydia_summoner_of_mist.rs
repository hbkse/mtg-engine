use crate::helpers::*;
use crate::ids::RYDIA_SUMMONER_OF_MIST;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Rydia, Summoner of Mist: Landfall — Whenever a land you control enters, you may discard a card. If you do, draw a card.
// Summon — {X}, {T}: Return target Saga card with mana value X from your graveyard to the battlefield with a finality counter on it. It gains haste until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RYDIA_SUMMONER_OF_MIST,
        "Rydia, Summoner of Mist",
        "{R}{G}",
        &["Human", "Shaman"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may discard a card. If you do, draw a card."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![Cost::Mana(cost("{X}")), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::in_zone(FilterZone::Graveyard)
                        .subtype("Saga")
                        .you_own()
                        .mana_value_amount(Amount::X),
                )],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![(mtg_engine_core::object::CounterKind::finality(), Amount::Fixed(1))],
                        under: None,
                        attached_to: None,
                    }.named("entered"),
                    Effect::gain_keyword(Objects::named("entered"), Haste),
                ]),
            )
        })
        .with_text("Summon — {X}, {T}: Return target Saga card with mana value X from your graveyard to the battlefield with a finality counter on it. It gains haste until end of turn. Activate only as a sorcery."),
    )
}
