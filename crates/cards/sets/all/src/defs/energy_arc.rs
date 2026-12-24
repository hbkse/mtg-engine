use crate::ids::ENERGY_ARC;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Energy Arc: Untap any number of target creatures. Prevent all combat damage that would be dealt to and dealt by those creatures this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENERGY_ARC, "Energy Arc", "{W}{U}").spell(
        vec![TargetSpec::creature().any_number()],
        Effect::seq(vec![
            Effect::Untap(Objects::EachTarget),
            DamageShield::to(DamageTo::EachTarget).combat().effect(),
            DamageShield::dealt_by(Objects::EachTarget)
                .combat()
                .effect(),
        ]),
    )
}
