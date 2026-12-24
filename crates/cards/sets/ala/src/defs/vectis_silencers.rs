use crate::helpers::*;
use crate::ids::VECTIS_SILENCERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Vectis Silencers: {2}{B}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VECTIS_SILENCERS,
        "Vectis Silencers",
        "{2}{U}",
        &["Human", "Rogue"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
        )
        .with_text("{2}{B}: This creature gains deathtouch until end of turn."),
    )
}
