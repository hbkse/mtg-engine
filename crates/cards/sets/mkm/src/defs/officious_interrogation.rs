use crate::helpers::*;
use crate::ids::OFFICIOUS_INTERROGATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Officious Interrogation: This spell costs {W}{U} more to cast for each target beyond the first.
// Choose any number of target players. Investigate X times, where X is the total number of creatures those players control.
pub fn card() -> CardDefinition {
    // Two players: the creatures each chosen player controls (a player is
    // chosen once, 115.3), counted once as it begins (107.3c, 608.2h).
    let creatures_of = |i| count(ObjectFilter::creature().controlled_by_target(i));
    CardDefinition::instant(OFFICIOUS_INTERROGATION, "Officious Interrogation", "{W}{U}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{W}{U}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::player().any_number()],
            Effect::Repeat {
                times: Amount::Minus(
                    Box::new(creatures_of(0)),
                    Box::new(Amount::Scaled(Box::new(creatures_of(1)), -1)),
                ),
                effect: Box::new(Effect::investigate()),
            },
        )
}
