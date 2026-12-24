use crate::ids::ICEMAN_AND_FIRESTAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Iceman and Firestar: Flying
// Whenever you cast a blue spell, tap up to one target creature.
// Whenever you cast a red spell, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICEMAN_AND_FIRESTAR,
        "Iceman and Firestar",
        "{2}{U/R}{U/R}",
        &["Mutant", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Blue)),
            vec![TargetSpec::creature().optional()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever you cast a blue spell, tap up to one target creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Red)),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text(
            "Whenever you cast a red spell, you may discard a card. If you do, draw a card.",
        ),
    )
}
