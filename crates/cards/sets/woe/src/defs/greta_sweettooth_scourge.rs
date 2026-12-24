use crate::helpers::*;
use crate::ids::GRETA_SWEETTOOTH_SCOURGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Greta, Sweettooth Scourge: When Greta enters, create a Food token.
// {G}, Sacrifice a Food: Put a +1/+1 counter on target creature. Activate only as a sorcery.
// {1}{B}, Sacrifice a Food: You draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    let sacrifice_food =
        || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control());
    CardDefinition::creature(
        GRETA_SWEETTOOTH_SCOURGE,
        "Greta, Sweettooth Scourge",
        "{1}{B}{G}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("woe", token_ids::FOOD), 1))
            .with_text("When Greta enters, create a Food token."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{G}"), sacrifice_food()],
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text("{G}, Sacrifice a Food: Put a +1/+1 counter on target creature. Activate only as a sorcery."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), sacrifice_food()],
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("{1}{B}, Sacrifice a Food: You draw a card and you lose 1 life."),
    )
}
