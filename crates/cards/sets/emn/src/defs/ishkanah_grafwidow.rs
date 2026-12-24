use crate::helpers::*;
use crate::ids::ISHKANAH_GRAFWIDOW;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ishkanah, Grafwidow: Reach
// Delirium — When Ishkanah enters, if there are four or more card types among cards in your graveyard, create three 1/2 green Spider creature tokens with reach.
// {6}{B}: Target opponent loses 1 life for each Spider you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ISHKANAH_GRAFWIDOW,
        "Ishkanah, Grafwidow",
        "{4}{G}",
        &["Spider"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            delirium(),
            vec![],
            Effect::create_tokens(token("emn", token_ids::SPIDER_1_2_GREEN), 3),
        )
        .with_text("Delirium — When Ishkanah enters, if there are four or more card types among cards in your graveyard, create three 1/2 green Spider creature tokens with reach."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{6}{B}")],
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: count(ObjectFilter::permanent().subtype("Spider").you_control()),
            },
        )
        .with_text("{6}{B}: Target opponent loses 1 life for each Spider you control."),
    )
}
