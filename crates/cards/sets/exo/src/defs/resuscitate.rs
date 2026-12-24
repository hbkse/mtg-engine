use crate::helpers::*;
use crate::ids::RESUSCITATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Resuscitate: Until end of turn, creatures you control gain "{1}: Regenerate this creature."
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESUSCITATE, "Resuscitate", "{1}{G}").spell(
        vec![],
        Effect::gain_ability(
            Objects::Matching(creatures_you_control()),
            Ability::activated(vec![mana("{1}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{1}: Regenerate this creature."),
        ),
    )
}
