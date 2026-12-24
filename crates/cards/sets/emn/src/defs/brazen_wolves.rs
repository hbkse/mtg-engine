use crate::ids::BRAZEN_WOLVES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Brazen Wolves: Whenever this creature attacks, it gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRAZEN_WOLVES, "Brazen Wolves", "{2}{R}", &["Wolf"], 2, 3)
        .with_ability(
            Ability::when_attacks(Effect::pump_self(2, 0))
                .with_text("Whenever this creature attacks, it gets +2/+0 until end of turn."),
        )
}
