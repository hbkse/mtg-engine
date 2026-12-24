use crate::helpers::*;
use crate::ids::BROODMATE_TYRANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Broodmate Tyrant: Flying
// When this creature enters, create a 5/5 red Dragon creature token with flying.
// Encore {5}{B}{R}{G} ({5}{B}{R}{G}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROODMATE_TYRANT,
        "Broodmate Tyrant",
        "{4}{B}{R}{G}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("fra", token_ids::DRAGON_5_5_RED),
            1,
        ))
        .with_text(
            "When this creature enters, create a 5/5 red Dragon creature token with flying.",
        ),
    )
    .with_ability(Ability::encore("{5}{B}{R}{G}"))
}
