use crate::ids::CAPTAINS_MANEUVER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Captain's Maneuver: The next X damage that would be dealt to target creature, planeswalker, or player this turn is dealt to another target creature, planeswalker, or player instead.
pub fn card() -> CardDefinition {
    // Not a battle.
    let recipient = || {
        TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Player(ControllerFilter::Any),
            TargetFilter::Object(
                ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Planeswalker]),
            ),
        ]))
    };
    CardDefinition::instant(CAPTAINS_MANEUVER, "Captain's Maneuver", "{X}{R}{W}").spell(
        // Rule 115.3: "another target", so two different ones.
        vec![recipient(), recipient()],
        DamageShield::to(DamageTo::Target(0))
            .next(Amount::X)
            .redirect_to(DamageTo::Target(1))
            .effect(),
    )
}
