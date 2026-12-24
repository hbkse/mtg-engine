use crate::helpers::*;
use crate::ids::SPECTRAL_DELUGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Spectral Deluge: Return each creature your opponents control with toughness X or less to its owner's hand, where X is the number of Islands you control.
// Foretell {1}{U}{U} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPECTRAL_DELUGE, "Spectral Deluge", "{4}{U}{U}")
        .with_ability(Ability::foretell("{1}{U}{U}"))
        .spell(
            vec![],
            Effect::ReturnToHand(Objects::Matching(
                opponents_creature()
                    // Found as the spell resolves (its ruling).
                    .max_toughness_amount(count(
                        ObjectFilter::permanent().subtype("Island").you_control(),
                    )),
            )),
        )
}
