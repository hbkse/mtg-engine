use crate::helpers::*;
use crate::ids::COLOSSAL_GRAVE_REAVER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Colossal Grave-Reaver: Flying
// Whenever this creature enters or attacks, mill three cards.
// Whenever one or more creature cards are put into your graveyard from your library, put one of them onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COLOSSAL_GRAVE_REAVER, "Colossal Grave-Reaver", "{6}{B}{G}", &["Dragon"], 7, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
            )
            .with_text("Whenever this creature enters or attacks, mill three cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Library)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Creature)
                                .you_own(),
                        ),
                ),
                vec![],
                Effect::seq(vec![
                    // "One of them": the cards that were put there together,
                    // chosen as this resolves among those still there.
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_graveyard().among(Objects::named("them")),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::put_onto_battlefield(Objects::named("chosen")),
                ]),
            )
            .with_text("Whenever one or more creature cards are put into your graveyard from your library, put one of them onto the battlefield."),
        )
}
