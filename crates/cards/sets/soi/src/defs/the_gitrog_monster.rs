use crate::ids::THE_GITROG_MONSTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Gitrog Monster: Deathtouch
// At the beginning of your upkeep, sacrifice The Gitrog Monster unless you sacrifice a land.
// You may play an additional land on each of your turns.
// Whenever one or more land cards are put into your graveyard from anywhere, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_GITROG_MONSTER,
        "The Gitrog Monster",
        "{3}{B}{G}",
        &["Frog", "Horror"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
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
        .with_text("At the beginning of your upkeep, sacrifice The Gitrog Monster unless you sacrifice a land."),
    )
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Any)
                    .to(FilterZone::Graveyard)
                    .object(
                        ObjectFilter::in_zone(FilterZone::Graveyard)
                            .with_type(CardType::Land)
                            .you_own()
                            .token(false),
                    ),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more land cards are put into your graveyard from anywhere, draw a card."),
    )
}
