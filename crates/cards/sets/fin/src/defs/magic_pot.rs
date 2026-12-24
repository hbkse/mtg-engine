use crate::helpers::*;
use crate::ids::MAGIC_POT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Magic Pot: When this creature dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// {2}, {T}: Exile target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGIC_POT,
        "Magic Pot",
        "{3}",
        &["Goblin", "Construct"],
        1,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::create_tokens(token("fin", token_ids::TREASURE), 1),
        )
        .with_text("When this creature dies, create a Treasure token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("{2}, {T}: Exile target card from a graveyard."),
    )
}
