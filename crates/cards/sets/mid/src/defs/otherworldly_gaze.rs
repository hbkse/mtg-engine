use crate::ids::OTHERWORLDLY_GAZE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Otherworldly Gaze: Surveil 3. (Look at the top three cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// Flashback {1}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(OTHERWORLDLY_GAZE, "Otherworldly Gaze", "{U}")
        .with_ability(Ability::flashback("{1}{U}"))
        .spell(vec![], Effect::surveil(3))
}
