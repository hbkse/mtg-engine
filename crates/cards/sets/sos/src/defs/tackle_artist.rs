use crate::helpers::*;
use crate::ids::TACKLE_ARTIST;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Tackle Artist: Trample
// Opus — Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature. If five or more mana was spent to cast that spell, put two +1/+1 counters on this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TACKLE_ARTIST, "Tackle Artist", "{3}{R}", &["Orc", "Sorcerer"], 4, 3)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::if_else(
                    five_or_more_mana_spent(Objects::Triggering),
                    Effect::plus_one_counters_on_self(2),
                    Effect::plus_one_counters_on_self(1),
                ),
            )
            .with_text("Opus — Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature. If five or more mana was spent to cast that spell, put two +1/+1 counters on this creature instead."),
        )
}
