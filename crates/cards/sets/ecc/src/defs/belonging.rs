use crate::helpers::token;
use crate::ids::BELONGING;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Belonging: When this creature enters, create three 1/1 colorless Shapeshifter creature tokens with changeling. (They're every creature type.)
// Encore {6}{W}{W} ({6}{W}{W}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELONGING,
        "Belonging",
        "{5}{W}",
        &["Elemental", "Incarnation"],
        6,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("ecl", token_ids::SHAPESHIFTER_1_1_COLORLESS),
            3,
        ))
        .with_text("When this creature enters, create three 1/1 colorless Shapeshifter creature tokens with changeling."),
    )
    .with_ability(Ability::encore("{6}{W}{W}"))
}
