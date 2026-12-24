use crate::helpers::*;
use crate::ids::SARPADIAN_EMPIRES_VOL_VII;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::Color;

// Sarpadian Empires, Vol. VII: As this artifact enters, choose white Citizen, blue Camarid, black Thrull, red Goblin, or green Saproling.
// {3}, {T}: Create a 1/1 creature token of the chosen color and type.
pub fn card() -> CardDefinition {
    // No Scryfall token set prints a 1/1 blue Camarid or a 1/1 black
    // Thrull: those are made as the text describes them (rule 111.4).
    let tokens = vec![
        ("Citizen", token("uma", token_ids::CITIZEN_1_1_WHITE)),
        (
            "Camarid",
            CardDefinition::creature_token("Camarid", &[Color::Blue], &["Camarid"], 1, 1),
        ),
        (
            "Thrull",
            CardDefinition::creature_token("Thrull", &[Color::Black], &["Thrull"], 1, 1),
        ),
        ("Goblin", token("tsr", token_ids::GOBLIN_1_1_RED)),
        ("Saproling", token("tsr", token_ids::SAPROLING)),
    ];
    CardDefinition::artifact(
        SARPADIAN_EMPIRES_VOL_VII,
        "Sarpadian Empires, Vol. VII",
        "{3}",
    )
    .with_subtypes(&["Book"])
    // Rule 614.12a: each option is a color and a creature type together.
    .with_ability(Ability::as_enters_choose_among(
        EnterChoiceKind::CreatureType,
        &["Citizen", "Camarid", "Thrull", "Goblin", "Saproling"],
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            // Rule 607.2d: the token the choice names.
            Effect::seq(
                tokens
                    .into_iter()
                    .map(|(kind, token)| {
                        Effect::when(
                            Condition::ChosenTypeIs(kind.into()),
                            Effect::create_tokens(token, 1),
                        )
                    })
                    .collect(),
            ),
        )
        .with_text("{3}, {T}: Create a 1/1 creature token of the chosen color and type."),
    )
}
