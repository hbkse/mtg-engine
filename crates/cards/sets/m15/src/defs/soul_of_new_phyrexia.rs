use crate::helpers::*;
use crate::ids::SOUL_OF_NEW_PHYREXIA;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Soul of New Phyrexia: Trample
// {5}: Permanents you control gain indestructible until end of turn.
// {5}, Exile this card from your graveyard: Permanents you control gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    // Rule 611.2c: only the permanents you control as it resolves.
    let indestructible = || {
        Effect::gain_keyword(
            Objects::Matching(ObjectFilter::permanent().you_control()),
            Indestructible,
        )
    };
    CardDefinition::creature(
        SOUL_OF_NEW_PHYREXIA,
        "Soul of New Phyrexia",
        "{6}",
        &["Phyrexian", "Avatar"],
        6,
        6,
    )
    .also_type(Artifact)
    .with_keywords(&[Trample])
    .with_ability(
        Ability::activated(vec![mana("{5}")], vec![], indestructible())
            .with_text("{5}: Permanents you control gain indestructible until end of turn."),
    )
    .with_ability(graveyard_ability(
        vec![mana("{5}"), Cost::ExileThis],
        indestructible(),
        None,
        "{5}, Exile this card from your graveyard: Permanents you control gain indestructible until end of turn.",
    ))
}
