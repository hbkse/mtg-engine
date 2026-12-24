use crate::helpers::*;
use crate::ids::POISON_DART_FROG;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Poison Dart Frog: Reach
// {T}: Add one mana of any color.
// {2}: This creature gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POISON_DART_FROG,
        "Poison Dart Frog",
        "{1}{G}",
        &["Frog"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
        )
        .with_text("{2}: This creature gains deathtouch until end of turn."),
    )
}
