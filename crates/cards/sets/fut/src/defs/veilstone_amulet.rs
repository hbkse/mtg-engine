use crate::helpers::*;
use crate::ids::VEILSTONE_AMULET;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Veilstone Amulet: Whenever you cast a spell, creatures you control can't be the targets of spells or abilities your opponents control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VEILSTONE_AMULET, "Veilstone Amulet", "{3}").with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            // Rule 611.2c: it changes the rules, so it also covers
            // creatures that enter later this turn.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CantBeTargeted {
                filter: creatures_you_control(),
                spells: Some(ObjectFilter::spell().opponent_controls()),
                abilities: Some(ObjectFilter::in_zone(FilterZone::Any).opponent_controls()),
            })]),
        )
        .with_text("Whenever you cast a spell, creatures you control can't be the targets of spells or abilities your opponents control this turn."),
    )
}
