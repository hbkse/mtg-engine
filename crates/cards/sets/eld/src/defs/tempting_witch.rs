use crate::helpers::*;
use crate::ids::TEMPTING_WITCH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tempting Witch: When this creature enters, create a Food token.
// {2}, {T}, Sacrifice a Food: Target player loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPTING_WITCH,
        "Tempting Witch",
        "{2}{B}",
        &["Human", "Warlock"],
        1,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("eld", token_ids::FOOD), 1))
            .with_text("When this creature enters, create a Food token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control()),
            ],
            vec![TargetSpec::player()],
            lose(3, PlayerRef::Target(0)),
        )
        .with_text("{2}, {T}, Sacrifice a Food: Target player loses 3 life."),
    )
}
