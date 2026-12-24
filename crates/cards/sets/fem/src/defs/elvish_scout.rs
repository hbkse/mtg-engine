use crate::helpers::*;
use crate::ids::ELVISH_SCOUT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elvish Scout: {G}, {T}: Untap target attacking creature you control. Prevent all combat damage that would be dealt to and dealt by it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELVISH_SCOUT, "Elvish Scout", "{G}", &["Elf", "Scout"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{G}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().you_control(),
                )],
                Effect::seq(vec![
                    Effect::Untap(Objects::Target(0)),
                    DamageShield::to(DamageTo::Target(0)).combat().effect(),
                    DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
                ]),
            )
            .with_text("{G}, {T}: Untap target attacking creature you control. Prevent all combat damage that would be dealt to and dealt by it this turn."),
        )
}
