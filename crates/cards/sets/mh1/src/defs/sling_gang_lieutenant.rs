use crate::helpers::*;
use crate::ids::SLING_GANG_LIEUTENANT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sling-Gang Lieutenant: When this creature enters, create two 1/1 red Goblin creature tokens.
// Sacrifice a Goblin: Target player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLING_GANG_LIEUTENANT,
        "Sling-Gang Lieutenant",
        "{3}{B}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("mh1", token_ids::GOBLIN_1_1_RED),
            2,
        ))
        .with_text("When this creature enters, create two 1/1 red Goblin creature tokens."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Goblin"),
            )],
            vec![TargetSpec::player()],
            Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
        )
        .with_text("Sacrifice a Goblin: Target player loses 1 life and you gain 1 life."),
    )
}
