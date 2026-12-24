use crate::helpers::*;
use crate::ids::ELVISH_DREADLORD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Elvish Dreadlord: Deathtouch
// When this creature dies, non-Elf creatures get -3/-3 until end of turn.
// Encore {5}{B}{B} ({5}{B}{B}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_DREADLORD,
        "Elvish Dreadlord",
        "{3}{B}{B}",
        &["Zombie", "Elf"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::when_dies(Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().not_subtype("Elf")),
            power: Amount::Fixed(-3),
            toughness: Amount::Fixed(-3),
        })
        .with_text("When this creature dies, non-Elf creatures get -3/-3 until end of turn."),
    )
    .with_ability(Ability::encore("{5}{B}{B}"))
}
