use crate::helpers::*;
use crate::ids::ICONIC_SHIELD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Iconic Shield: Equipped creature gets +1/+2 and has "Whenever this creature attacks, another target attacking creature gains indestructible until end of turn." (Damage and effects that say "destroy" don't destroy it.)
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ICONIC_SHIELD, "Iconic Shield", "{W}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().other(),
                )],
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            )
            .with_text("Whenever this creature attacks, another target attacking creature gains indestructible until end of turn."),
        ))
}
