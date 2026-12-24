use crate::helpers::*;
use crate::ids::SUN_SPIDER_NIMBLE_WEBBER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Sun-Spider, Nimble Webber: During your turn, Sun-Spider has flying.
// When Sun-Spider enters, search your library for an Aura or Equipment card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUN_SPIDER_NIMBLE_WEBBER,
        "Sun-Spider, Nimble Webber",
        "{3}{W/U}",
        &["Spider", "Human", "Hero"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
    .with_ability(
        Ability::when_enters(Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library()
                .with(Predicate::Subtype(strings(&["Aura", "Equipment"]))),
            max: Amount::Fixed(1),
            together: vec![],
            destination: CardDestination::Hand,
        })
        .with_text("When Sun-Spider enters, search your library for an Aura or Equipment card, reveal it, put it into your hand, then shuffle."),
    )
}
