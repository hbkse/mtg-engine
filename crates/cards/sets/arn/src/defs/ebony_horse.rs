use crate::helpers::*;
use crate::ids::EBONY_HORSE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ebony Horse: {2}, {T}: Untap target attacking creature you control. Prevent all combat damage that would be dealt to and dealt by that creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EBONY_HORSE, "Ebony Horse", "{3}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().you_control(),
            )],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                DamageShield::to(DamageTo::Target(0)).combat().effect(),
                DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
            ]),
        )
        .with_text("{2}, {T}: Untap target attacking creature you control. Prevent all combat damage that would be dealt to and dealt by that creature this turn."),
    )
}
