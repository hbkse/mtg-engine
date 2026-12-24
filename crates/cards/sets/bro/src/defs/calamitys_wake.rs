use crate::helpers::*;
use crate::ids::CALAMITYS_WAKE;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Calamity's Wake: Exile all graveyards. Players can't cast noncreature spells this turn. Exile Calamity's Wake.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CALAMITYS_WAKE, "Calamity's Wake", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Exile {
                what: Objects::Matching(ObjectFilter::card_in_graveyard()),
                until_source_leaves: false,
            },
            // Rules 101.2, 611.2c: a rule for the rest of the turn.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CantCast {
                spells: noncreature_spell(),
                casters: Who::Any,
            })]),
            Effect::exile(Objects::This),
        ]),
    )
}
