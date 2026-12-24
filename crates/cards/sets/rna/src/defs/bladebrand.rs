use crate::ids::BLADEBRAND;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bladebrand: Target creature gains deathtouch until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLADEBRAND, "Bladebrand", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_ability(Objects::Target(0), Ability::Keyword(Deathtouch)),
            Effect::draw(1),
        ]),
    )
}
