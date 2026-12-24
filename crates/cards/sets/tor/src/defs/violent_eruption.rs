use crate::ids::VIOLENT_ERUPTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Violent Eruption: Violent Eruption deals 4 damage divided as you choose among any number of targets.
// Madness {1}{R}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(VIOLENT_ERUPTION, "Violent Eruption", "{1}{R}{R}{R}")
        // Rule 601.2d: the division is announced with the targets.
        .spell(
            vec![TargetSpec::any_target().divided(4)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_ability(Ability::madness("{1}{R}{R}"))
}
