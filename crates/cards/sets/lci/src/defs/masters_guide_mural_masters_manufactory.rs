use crate::helpers::*;
use crate::ids::MASTERS_GUIDE_MURAL_MASTERS_MANUFACTORY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Master's Guide-Mural: When this artifact enters, create a 4/4 white and blue Golem artifact creature token.
// Craft with artifact {4}{W}{W}{U} ({4}{W}{W}{U}, Exile this artifact, Exile another artifact you control or an artifact card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Master's Manufactory: {T}: Create a 4/4 white and blue Golem artifact creature token. Activate only if this artifact or another artifact entered the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    let golem = || Effect::create_tokens(token("lci", token_ids::GOLEM_4_4_WHITE_BLUE), 1);
    CardDefinition::artifact(
        MASTERS_GUIDE_MURAL_MASTERS_MANUFACTORY,
        "Master's Guide-Mural",
        "{3}{W}{U}",
    )
    .with_ability(
        Ability::when_enters(golem())
            .with_text("When this artifact enters, create a 4/4 white and blue Golem artifact creature token."),
    )
    .with_ability(craft_with("artifact", CardType::Artifact, "{4}{W}{W}{U}"))
    .with_back_face(
        CardDefinition::artifact(MASTERS_GUIDE_MURAL_MASTERS_MANUFACTORY, "Master's Manufactory", "")
            .with_color_indicator(&[Color::White, Color::Blue])
            .with_ability(
                activated(
                    vec![Cost::Tap],
                    vec![],
                    golem(),
                    false,
                    false,
                    // Rule 110.2: an artifact that entered under your control
                    // this turn (this one included).
                    Some(Condition::happened_this_turn(
                        EventFilter::enters(
                            ObjectFilter::permanent().with_type(CardType::Artifact),
                        )
                        .by(Who::You),
                    )),
                )
                .with_text("{T}: Create a 4/4 white and blue Golem artifact creature token. Activate only if this artifact or another artifact entered the battlefield under your control this turn."),
            ),
    )
}
