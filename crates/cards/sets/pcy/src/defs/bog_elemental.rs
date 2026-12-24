use crate::ids::BOG_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color::White;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bog Elemental: Protection from white
// At the beginning of your upkeep, sacrifice this creature unless you sacrifice a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOG_ELEMENTAL,
        "Bog Elemental",
        "{3}{B}{B}",
        &["Elemental"],
        5,
        4,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(White),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text(
            "At the beginning of your upkeep, sacrifice this creature unless you sacrifice a land.",
        ),
    )
}
