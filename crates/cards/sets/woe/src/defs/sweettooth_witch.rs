use crate::helpers::*;
use crate::ids::SWEETTOOTH_WITCH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sweettooth Witch: When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// {2}, Sacrifice a Food: Target player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWEETTOOTH_WITCH,
        "Sweettooth Witch",
        "{2}{B}",
        &["Human", "Warlock"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("woe", token_ids::FOOD), 1))
            .with_text("When this creature enters, create a Food token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control()),
            ],
            vec![TargetSpec::player()],
            lose(2, PlayerRef::Target(0)),
        )
        .with_text("{2}, Sacrifice a Food: Target player loses 2 life."),
    )
}
