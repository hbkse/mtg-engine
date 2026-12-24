use crate::helpers::*;
use crate::ids::LOCTHWAIN_GARGOYLE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Locthwain Gargoyle: {4}: This creature gets +2/+0 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOCTHWAIN_GARGOYLE,
        "Locthwain Gargoyle",
        "{1}",
        &["Gargoyle"],
        0,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{4}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 0),
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            ]),
        )
        .with_text("{4}: This creature gets +2/+0 and gains flying until end of turn."),
    )
}
