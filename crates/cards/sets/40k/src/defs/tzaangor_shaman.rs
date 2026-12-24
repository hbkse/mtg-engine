use crate::helpers::*;
use crate::ids::TZAANGOR_SHAMAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Tzaangor Shaman: Flying
// Sorcerous Elixir — Whenever this creature deals combat damage to a player, copy the next instant or sorcery spell you cast this turn when you cast it. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TZAANGOR_SHAMAN, "Tzaangor Shaman", "{2}{U}{R}", &["Mutant", "Shaman"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                // Rules 603.7a / 707.10c: a delayed triggered ability; the
                // copy may get new targets.
                Effect::delayed(DelayedAt::YouNextCast(instant_or_sorcery_spell()), Effect::copy_spell(Objects::Triggering)).this_turn(),
            )
            .with_text("Sorcerous Elixir — Whenever this creature deals combat damage to a player, copy the next instant or sorcery spell you cast this turn when you cast it. You may choose new targets for the copy."),
        )
}
