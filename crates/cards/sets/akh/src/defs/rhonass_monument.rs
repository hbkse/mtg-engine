use crate::helpers::*;
use crate::ids::RHONASS_MONUMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Rhonas's Monument: Green creature spells you cast cost {1} less to cast.
// Whenever you cast a creature spell, target creature you control gets +2/+2 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RHONASS_MONUMENT, "Rhonas's Monument", "{3}").legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Creature).color(Color::Green),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Creature)),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![Effect::pump(0, 2, 2), Effect::gain_keyword(Objects::Target(0), Keyword::Trample)]),
        )
        .with_text("Whenever you cast a creature spell, target creature you control gets +2/+2 and gains trample until end of turn."),
    )
}
