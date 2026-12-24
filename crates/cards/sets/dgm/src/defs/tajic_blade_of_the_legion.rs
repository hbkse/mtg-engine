use crate::helpers::*;
use crate::ids::TAJIC_BLADE_OF_THE_LEGION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tajic, Blade of the Legion: Indestructible
// Battalion — Whenever Tajic and at least two other creatures attack, Tajic gets +5/+5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TAJIC_BLADE_OF_THE_LEGION, "Tajic, Blade of the Legion", "{2}{R}{W}", &["Human", "Soldier"], 2, 2).legendary().with_keywords(&[Keyword::Indestructible])
        .with_ability(
            Ability::triggered(battalion(), vec![], Effect::pump_self(5, 5))
                .with_text("Battalion — Whenever Tajic and at least two other creatures attack, Tajic gets +5/+5 until end of turn."),
        )
}
