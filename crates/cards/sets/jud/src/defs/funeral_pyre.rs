use crate::helpers::*;
use crate::ids::FUNERAL_PYRE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Funeral Pyre: Exile target card from a graveyard. Its owner creates a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FUNERAL_PYRE, "Funeral Pyre", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::create_tokens_for(
                PlayerRef::OwnerOfTarget(0),
                token("dka", token_ids::SPIRIT_1_1_WHITE_FLYING),
                Amount::Fixed(1),
            ),
        ]),
    )
}
