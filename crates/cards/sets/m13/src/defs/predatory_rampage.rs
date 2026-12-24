use crate::ids::PREDATORY_RAMPAGE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Predatory Rampage: Creatures you control get +3/+3 until end of turn. Each creature your opponents control blocks this turn if able.
// Rule 611.2c: the +3/+3 applies to the creatures there as it resolves; the
// requirement is a rule for the turn, so it applies to creatures your
// opponents control later too (a player ability until end of turn).
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PREDATORY_RAMPAGE, "Predatory Rampage", "{3}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().you_control()),
                power: 3.into(),
                toughness: 3.into(),
            },
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature().opponent_controls(),
                restriction: Restriction::BlocksIfAble,
            })]),
        ]),
    )
}
