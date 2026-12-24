use crate::helpers::*;
use crate::ids::DAL_REL_AUGMENT_ORPHAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Dal R'El, Augment Orphan: Landfall — Whenever a land you control enters, add {R} or {G}.
// {3}, Sacrifice a land: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAL_REL_AUGMENT_ORPHAN,
        "Dal R'El, Augment Orphan",
        "{1}{R}{G}",
        &["Human", "Mutant", "Rogue"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::produce(ManaProduce::Choice {
                options: vec![ManaType::Red, ManaType::Green],
                count: 1,
            }),
        )
        .with_text("Landfall — Whenever a land you control enters, add {R} or {G}."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{3}, Sacrifice a land: Draw a card."),
    )
}
