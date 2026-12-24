use crate::helpers::*;
use crate::ids::SPECTACULAR_SKYWHALE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Spectacular Skywhale: Flying
// Opus — Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn. If five or more mana was spent to cast that spell, put three +1/+1 counters on this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPECTACULAR_SKYWHALE, "Spectacular Skywhale", "{2}{U}{R}", &["Elemental", "Whale"], 1, 4)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::if_else(
                    five_or_more_mana_spent(Objects::Triggering),
                    Effect::plus_one_counters_on_self(3),
                    Effect::pump_self(3, 0),
                ),
            )
            .with_text("Opus — Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn. If five or more mana was spent to cast that spell, put three +1/+1 counters on this creature instead."),
        )
}
