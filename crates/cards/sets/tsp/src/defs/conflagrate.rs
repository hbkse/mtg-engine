use crate::ids::CONFLAGRATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Conflagrate: Conflagrate deals X damage divided as you choose among any number of targets.
// Flashback—{R}{R}, Discard X cards. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONFLAGRATE, "Conflagrate", "{X}{X}{R}")
        // Rules 702.34a / 107.3a: X is announced for the flashback cost's
        // "Discard X cards" too.
        .with_ability(Ability::flashback("{R}{R}"))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::DiscardX))
        .spell(
            // Rule 601.2d: the division is announced with the targets.
            vec![TargetSpec::any_target().divided_x()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
}
