use crate::ids::HIGHLAND_WEALD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType;

// Highland Weald: This land enters tapped.
// {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(HIGHLAND_WEALD, "Highland Weald")
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Red,
            ManaType::Green,
        ]))
}
