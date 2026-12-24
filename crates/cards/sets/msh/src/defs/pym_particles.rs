use crate::ids::PYM_PARTICLES;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Pym Particles: Target creature gains vigilance until end of turn and can't be blocked this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PYM_PARTICLES, "Pym Particles", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Vigilance),
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            Effect::draw(1),
        ]),
    )
}
