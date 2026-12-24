use crate::helpers::*;
use crate::ids::SHRIEKWOOD_DEVOURER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Shriekwood Devourer: Trample
// Whenever you attack with one or more creatures, untap up to X lands, where X is the greatest power among those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHRIEKWOOD_DEVOURER,
        "Shriekwood Devourer",
        "{5}{G}{G}",
        &["Treefolk"],
        7,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        // Rules 508.3d / 603.2c: "those creatures" are the ones declared as
        // attackers.
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked).object(creatures_you_control()),
            ),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .tapped(true),
                    count: Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::creature().among(Objects::named("them")),
                        ),
                        what: Aggregate::GreatestPower,
                    },
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::Untap(Objects::named("chosen")),
            ]),
        )
        .with_text("Whenever you attack with one or more creatures, untap up to X lands, where X is the greatest power among those creatures."),
    )
}
