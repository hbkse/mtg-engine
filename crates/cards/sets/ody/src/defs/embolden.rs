use crate::ids::EMBOLDEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::TargetSpec;

// Embolden: Prevent the next 4 damage that would be dealt this turn to any number of targets, divided as you choose.
// Flashback {1}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(EMBOLDEN, "Embolden", "{2}{W}")
        // Rules 601.2d / 615.7: a shield for each target with its share.
        .spell(
            vec![TargetSpec::any_target().divided(4)],
            DamageShield::to(DamageTo::EachTarget)
                .next(Amount::Listings)
                .effect(),
        )
        .with_ability(Ability::flashback("{1}{W}"))
}
