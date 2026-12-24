use crate::ids::VICIOUS_KAVU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vicious Kavu: Whenever this creature attacks, it gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VICIOUS_KAVU, "Vicious Kavu", "{1}{B}{R}", &["Kavu"], 2, 2)
        .with_ability(
            Ability::when_attacks(Effect::pump_self(2, 0))
                .with_text("Whenever this creature attacks, it gets +2/+0 until end of turn."),
        )
}
