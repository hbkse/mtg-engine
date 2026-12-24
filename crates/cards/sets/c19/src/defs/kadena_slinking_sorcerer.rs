use crate::helpers::creatures_you_control;
use crate::ids::KADENA_SLINKING_SORCERER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Kadena, Slinking Sorcerer: The first face-down creature spell you cast each turn costs {3} less to cast.
// Whenever a face-down creature you control enters, draw a card.
pub fn card() -> CardDefinition {
    let face_down_creature_spell = || {
        ObjectFilter::spell()
            .with_type(CardType::Creature)
            .face_down(true)
    };
    CardDefinition::creature(
        KADENA_SLINKING_SORCERER,
        "Kadena, Slinking Sorcerer",
        "{1}{B}{G}{U}",
        &["Snake", "Wizard", "Sorcerer"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().nth_among_spells_this_turn(1, face_down_creature_spell()),
        amount: 3,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().face_down(true)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a face-down creature you control enters, draw a card."),
    )
}
