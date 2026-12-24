use crate::helpers::*;
use crate::ids::EMERIAS_CALL_EMERIA_SHATTERED_SKYCLAVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;

// Emeria's Call: Create two 4/4 white Angel Warrior creature tokens with flying. Non-Angel creatures you control gain indestructible until your next turn.
// // Emeria, Shattered Skyclave: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        EMERIAS_CALL_EMERIA_SHATTERED_SKYCLAVE,
        "Emeria's Call",
        "{4}{W}{W}{W}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("znr", token_ids::ANGEL_WARRIOR_4_4_WHITE_FLYING), 2),
            // Rule 611.2c: the creatures at resolution, the tokens included.
            Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(
                Objects::Matching(creatures_you_control().not_subtype("Angel")),
                Keyword::Indestructible,
            ))),
        ]),
    )
    .with_modal_back_face(
        CardDefinition::land(
            EMERIAS_CALL_EMERIA_SHATTERED_SKYCLAVE,
            "Emeria, Shattered Skyclave",
        )
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(3),
        ))
        .with_ability(Ability::tap_for_mana(ManaType::White)),
    )
}
