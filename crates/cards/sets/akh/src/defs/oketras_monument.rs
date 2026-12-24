use crate::helpers::*;
use crate::ids::OKETRAS_MONUMENT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Oketra's Monument: White creature spells you cast cost {1} less to cast.
// Whenever you cast a creature spell, create a 1/1 white Warrior creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OKETRAS_MONUMENT, "Oketra's Monument", "{3}").legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Creature).color(Color::White),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            Effect::create_tokens(token("akh", token_ids::WARRIOR_1_1_WHITE_VIGILANCE), 1),
        )
        .with_text("Whenever you cast a creature spell, create a 1/1 white Warrior creature token with vigilance."),
    )
}
