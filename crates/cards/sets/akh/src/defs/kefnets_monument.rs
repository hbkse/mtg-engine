use crate::helpers::*;
use crate::ids::KEFNETS_MONUMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Kefnet's Monument: Blue creature spells you cast cost {1} less to cast.
// Whenever you cast a creature spell, target creature an opponent controls doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KEFNETS_MONUMENT, "Kefnet's Monument", "{3}").legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Creature).color(Color::Blue),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Creature)),
            vec![TargetSpec::object(opponents_creature())],
            Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
        )
        .with_text("Whenever you cast a creature spell, target creature an opponent controls doesn't untap during its controller's next untap step."),
    )
}
