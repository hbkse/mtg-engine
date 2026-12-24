use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::ids::GORILLA_WAR_CRY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gorilla War Cry: Cast this spell only during combat before blockers are declared.
// All creatures gain menace until end of turn. (They can't be blocked except by two or more creatures.)
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GORILLA_WAR_CRY, "Gorilla War Cry", "{1}{R}")
        .with_ability(
            // Rule 506.8b.
            Ability::CastOnly(Condition::DuringCombat {
                before_blockers: true,
            }),
        )
        .spell(
            vec![],
            then_draw_next_upkeep(Effect::gain_keyword(
                Objects::Matching(ObjectFilter::creature()),
                Keyword::Menace,
            )),
        )
}
