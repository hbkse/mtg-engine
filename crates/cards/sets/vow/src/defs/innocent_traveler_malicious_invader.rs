use crate::helpers::*;
use crate::ids::INNOCENT_TRAVELER_MALICIOUS_INVADER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Innocent Traveler: At the beginning of your upkeep, any opponent may sacrifice a creature of their choice. If no one does, transform this creature.
// // Malicious Invader: Flying
// This creature gets +2/+0 as long as an opponent controls a Human.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INNOCENT_TRAVELER_MALICIOUS_INVADER,
        "Innocent Traveler",
        "{2}{B}{B}",
        &["Human"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::EachOpponent,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature(),
                },
                then: None,
                otherwise: Some(Box::new(Effect::Transform(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, any opponent may sacrifice a creature of their choice. If no one does, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            INNOCENT_TRAVELER_MALICIOUS_INVADER,
            "Malicious Invader",
            "",
            &["Vampire"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::as_long_as(
            one_exists(ObjectFilter::permanent().subtype("Human").opponent_controls()),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        )),
    )
}
