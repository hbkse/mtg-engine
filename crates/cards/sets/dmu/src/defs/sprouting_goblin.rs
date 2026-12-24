use crate::helpers::*;
use crate::ids::SPROUTING_GOBLIN;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Sprouting Goblin: Kicker {G} (You may pay an additional {G} as you cast this spell.)
// When this creature enters, if it was kicked, search your library for a land card with a basic land type, reveal it, put it into your hand, then shuffle.
// {R}, {T}, Sacrifice a land: Draw a card.
pub fn card() -> CardDefinition {
    let mut filter = ObjectFilter::card_in_library().with_type(CardType::Land);
    for t in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        filter = filter.subtype(t);
    }
    CardDefinition::creature(
        SPROUTING_GOBLIN,
        "Sprouting Goblin",
        "{1}{R}",
        &["Goblin", "Druid"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{G}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::search_library(filter, 1, CardDestination::Hand),
        )
        .with_text("When this creature enters, if it was kicked, search your library for a land card with a basic land type, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{R}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Land).you_control()),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{R}, {T}, Sacrifice a land: Draw a card."),
    )
}
