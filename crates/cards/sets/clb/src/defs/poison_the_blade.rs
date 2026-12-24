use crate::helpers::*;
use crate::ids::POISON_THE_BLADE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Poison the Blade: Target creature gains deathtouch until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(POISON_THE_BLADE, "Poison the Blade", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            Effect::draw(1),
        ]),
    )
}
