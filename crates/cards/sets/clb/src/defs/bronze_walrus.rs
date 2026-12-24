use crate::helpers::*;
use crate::ids::BRONZE_WALRUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Bronze Walrus: When this creature enters, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRONZE_WALRUS, "Bronze Walrus", "{3}", &["Walrus"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::scry(2)).with_text("When this creature enters, scry 2."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
