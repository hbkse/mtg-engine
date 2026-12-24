use crate::helpers::*;
use crate::ids::DIDACT_ECHO;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Didact Echo: When this creature enters, draw a card.
// Descend 4 — This creature has flying as long as there are four or more permanent cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIDACT_ECHO,
        "Didact Echo",
        "{4}{U}",
        &["Spirit", "Cleric"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: count(permanent_card(FilterZone::Graveyard).you_control()),
            n: 4,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
