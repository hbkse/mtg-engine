use crate::ids::SIMIC_CHARM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Simic Charm: Choose one —
// • Target creature gets +3/+3 until end of turn.
// • Permanents you control gain hexproof until end of turn.
// • Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SIMIC_CHARM, "Simic Charm", "{G}{U}").modal(vec![
        (vec![TargetSpec::creature()], Effect::pump(0, 3, 3)),
        (
            vec![],
            // Only the permanents you control as it resolves (611.2c).
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::permanent().you_control()),
                Keyword::Hexproof,
            ),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    ])
}
