use crate::helpers::*;
use crate::ids::CABAL_CONDITIONING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cabal Conditioning: Any number of target players each discard a number of cards equal to the greatest mana value among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CABAL_CONDITIONING, "Cabal Conditioning", "{6}{B}").spell(
        vec![TargetSpec::player().any_number()],
        Effect::Discard {
            player: PlayerRef::EachTargetPlayer,
            count: Some(greatest_mana_value()),
        },
    )
}
