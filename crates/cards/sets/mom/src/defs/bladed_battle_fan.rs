use crate::helpers::*;
use crate::ids::BLADED_BATTLE_FAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bladed Battle-Fan: Flash
// When this Equipment enters, attach it to target creature you control. That creature gains indestructible until end of turn.
// Equipped creature gets +1/+0.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BLADED_BATTLE_FAN, "Bladed Battle-Fan", "{1}{B}", "{1}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::seq(vec![
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::Target(0),
                    },
                    // Ruling: it keeps indestructible after being unattached.
                    Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
                ]),
            )
            .with_text("When this Equipment enters, attach it to target creature you control. That creature gains indestructible until end of turn."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
}
