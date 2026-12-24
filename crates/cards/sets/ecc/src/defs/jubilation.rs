use crate::helpers::creatures_you_control;
use crate::ids::JUBILATION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Jubilation: When this creature enters, creatures you control get +2/+2 and gain trample until end of turn.
// Encore {7}{G}{G} ({7}{G}{G}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    let yours = || Objects::Matching(creatures_you_control());
    CardDefinition::creature(
        JUBILATION,
        "Jubilation",
        "{5}{G}",
        &["Elemental", "Incarnation"],
        5,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::pump(yours(), 2, 2),
            Effect::gain_keyword(yours(), Keyword::Trample),
        ]))
        .with_text("When this creature enters, creatures you control get +2/+2 and gain trample until end of turn."),
    )
    .with_ability(Ability::encore("{7}{G}{G}"))
}
