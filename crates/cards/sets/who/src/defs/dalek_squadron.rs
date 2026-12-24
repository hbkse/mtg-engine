use crate::ids::DALEK_SQUADRON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};

// Dalek Squadron: Menace
// Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DALEK_SQUADRON, "Dalek Squadron", "{2}{B}", &["Dalek"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Keyword(Keyword::Menace))
        .with_ability(Ability::myriad())
}
