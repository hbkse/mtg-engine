use crate::helpers::*;
use crate::ids::GRAVESTONE_STRIDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gravestone Strider: {1}: Add one mana of any color. Activate only once each turn.
// {2}, Exile this card from your graveyard: Exile target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVESTONE_STRIDER,
        "Gravestone Strider",
        "{2}",
        &["Golem"],
        1,
        3,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::mana_ability(
            vec![mana("{1}")],
            Effect::produce(ManaProduce::Choice {
                options: ANY_COLOR.to_vec(),
                count: 1,
            }),
        )
        .activate_only_once_each_turn(),
    )
    .with_ability(
        from_graveyard(
            vec![mana("{2}"), Cost::ExileThis],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::exile(Objects::Target(0)),
            false,
        )
        .with_text("{2}, Exile this card from your graveyard: Exile target card from a graveyard."),
    )
}
