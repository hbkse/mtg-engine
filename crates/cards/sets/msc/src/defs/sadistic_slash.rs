use crate::ids::SADISTIC_SLASH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sadistic Slash: Target creature gets -5/-5 until end of turn.
// Mayhem {1}{B} (You may cast this card from your graveyard for {1}{B} if you discarded it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SADISTIC_SLASH, "Sadistic Slash", "{3}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -5, -5))
        .with_ability(Ability::mayhem("{1}{B}"))
}
