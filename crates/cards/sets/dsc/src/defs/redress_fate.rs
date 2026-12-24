use crate::helpers::*;
use crate::ids::REDRESS_FATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Redress Fate: Return all artifact and enchantment cards from your graveyard to the battlefield.
// Miracle {3}{W} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REDRESS_FATE, "Redress Fate", "{6}{W}{W}")
        .with_ability(Ability::miracle("{3}{W}"))
        .spell(
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Artifact, CardType::Enchantment])
                    .you_own(),
            )),
        )
}
