use crate::ids::NIMBLECLAW_ADEPT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nimbleclaw Adept: Bigby's Hand — {T}: Untap two other target permanents. Activate only as a sorcery and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIMBLECLAW_ADEPT, "Nimbleclaw Adept", "{3}{U}", &["Dragon", "Wizard"], 2, 3).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().other()).exactly(Amount::Fixed(2))],
            Effect::Untap(Objects::EachTarget),
        )
        .activate_only_as_sorcery()
        .activate_only_once_each_turn()
        .with_text("Bigby's Hand — {T}: Untap two other target permanents. Activate only as a sorcery and only once each turn."),
    )
}
