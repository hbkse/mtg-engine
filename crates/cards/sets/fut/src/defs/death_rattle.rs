use crate::ids::DEATH_RATTLE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Death Rattle: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Destroy target nongreen creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEATH_RATTLE, "Death Rattle", "{5}{B}")
        .with_keywords(&[Keyword::Delve])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Green),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
}
