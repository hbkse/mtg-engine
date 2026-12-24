use crate::helpers::*;
use crate::ids::HERON_OF_HOPE;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Heron of Hope: Flying
// If you would gain life, you gain that much life plus 1 instead.
// {1}{W}: This creature gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HERON_OF_HOPE, "Heron of Hope", "{3}{W}", &["Bird"], 2, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::plus(1),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Lifelink),
            )
            .with_text("{1}{W}: This creature gains lifelink until end of turn."),
        )
}
