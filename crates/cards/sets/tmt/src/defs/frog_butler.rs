use crate::helpers::*;
use crate::ids::FROG_BUTLER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Frog Butler: Deathtouch
// {T}: Add one mana of any color.
// {2}: This creature gains reach until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FROG_BUTLER,
        "Frog Butler",
        "{1}{G}",
        &["Frog", "Spirit"],
        1,
        1,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::gain_keyword(Objects::This, Reach),
        )
        .with_text("{2}: This creature gains reach until end of turn."),
    )
}
