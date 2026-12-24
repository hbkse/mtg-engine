use crate::helpers::*;
use crate::ids::THE_STASIS_COFFIN;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Stasis Coffin: {2}, {T}, Exile The Stasis Coffin: You gain protection from everything until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_STASIS_COFFIN, "The Stasis Coffin", "{3}")
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::ExileThis],
                vec![],
                // Rule 702.16: protection from everything (every source).
                Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![Ability::Static(
                    StaticAbility::you_have(Ability::ProtectionFrom(ObjectFilter::in_zone(
                        FilterZone::Any,
                    ))),
                )]))),
            )
            .with_text("{2}, {T}, Exile The Stasis Coffin: You gain protection from everything until your next turn."),
        )
}
