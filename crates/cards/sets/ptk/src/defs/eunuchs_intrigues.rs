use crate::ids::EUNUCHS_INTRIGUES;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eunuchs' Intrigues: Target opponent chooses a creature they control. Other creatures they control can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EUNUCHS_INTRIGUES, "Eunuchs' Intrigues", "{2}{R}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Target(0),
                ObjectFilter::creature().controlled_by_target(0),
                1,
            )
            .named("chosen"),
            // Rule 611.2c: a rule for the rest of the turn, so it covers creatures that player gets later.
            Effect::this_turn_only(StaticAbility::Restriction {
                filter: ObjectFilter::creature()
                    .controlled_by_target(0)
                    .other_than(Objects::named("chosen")),
                restriction: Restriction::CantBlock,
            }),
        ]),
    )
}
