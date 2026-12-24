use crate::helpers::*;
use crate::ids::DARK_DABBLING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dark Dabbling: Regenerate target creature. Draw a card. (The next time the creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, also regenerate each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARK_DABBLING, "Dark Dabbling", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::regenerate(Objects::Target(0)),
            Effect::draw(1),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(instant_or_sorcery_in_your_graveyard()),
                    n: 2,
                },
                Effect::regenerate(Objects::Matching(
                    creatures_you_control().other_than_target(0),
                )),
            ),
        ]),
    )
}
