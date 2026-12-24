use crate::helpers::*;
use crate::ids::FORMIDABLE_SPEAKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Formidable Speaker: When this creature enters, you may discard a card. If you do, search your library for a creature card, reveal it, put it into your hand, then shuffle.
// {1}, {T}: Untap another target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORMIDABLE_SPEAKER,
        "Formidable Speaker",
        "{2}{G}",
        &["Elf", "Druid"],
        2,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Discard { count: 1 },
            // Rule 701.23a: search, then shuffle.
            then: Some(Box::new(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may discard a card. If you do, search your library for a creature card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{1}")), Cost::Tap],
            vec![TargetSpec::permanent().other()],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{1}, {T}: Untap another target permanent."),
    )
}
