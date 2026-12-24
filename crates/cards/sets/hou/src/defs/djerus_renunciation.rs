use crate::ids::DJERUS_RENUNCIATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Djeru's Renunciation: Tap up to two target creatures.
// Cycling {W} ({W}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DJERUS_RENUNCIATION, "Djeru's Renunciation", "{1}{W}")
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::Tap(Objects::EachTarget),
        )
        .with_ability(Ability::cycling("{W}"))
}
