use crate::helpers::*;
use crate::ids::RANSOM_NOTE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ransom Note: When this artifact enters, surveil 1.
// {2}, Sacrifice this artifact: Choose one —
// • Cloak the top card of your library.
// • Goad target creature.
// • Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RANSOM_NOTE, "Ransom Note", "{1}")
        .with_subtypes(&["Clue"])
        .with_ability(
            Ability::when_enters(Effect::surveil(1))
                .with_text("When this artifact enters, surveil 1."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                modes: vec![
                    SpellMode::new(vec![], Effect::cloak_top(1)),
                    SpellMode::new(
                        vec![TargetSpec::creature()],
                        Effect::goad(Objects::Target(0)),
                    ),
                    SpellMode::new(vec![], Effect::draw(1)),
                ],
                ..ActivatedAbility::new(
                    vec![mana("{2}"), Cost::SacrificeThis],
                    vec![],
                    Effect::seq(vec![]),
                )
            })
            .with_text("{2}, Sacrifice this artifact: Choose one —"),
        )
}
