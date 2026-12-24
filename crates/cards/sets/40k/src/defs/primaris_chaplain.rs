use crate::ids::PRIMARIS_CHAPLAIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Primaris Chaplain: Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)
// Rosarius — Whenever this creature attacks, it gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRIMARIS_CHAPLAIN, "Primaris Chaplain", "{2}{W}{B}", &["Astartes", "Cleric"], 3, 3)
        .with_ability(Ability::battle_cry())
        .with_ability(Ability::when_attacks(Effect::gain_keyword(Objects::This, Keyword::Indestructible)).with_text("Rosarius — Whenever this creature attacks, it gains indestructible until end of turn."))
}
