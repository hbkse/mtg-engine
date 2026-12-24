use crate::ids::FEELING_OF_DREAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Feeling of Dread: Tap up to two target creatures.
// Flashback {1}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEELING_OF_DREAD, "Feeling of Dread", "{1}{W}")
        .with_ability(Ability::flashback("{1}{U}"))
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::Tap(Objects::EachTarget),
        )
}
