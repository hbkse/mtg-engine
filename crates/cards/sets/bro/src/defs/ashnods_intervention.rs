use crate::ids::ASHNODS_INTERVENTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Ashnod's Intervention: Until end of turn, target creature gets +2/+0 and gains "When this creature dies or is put into exile from the battlefield, return it to its owner's hand."
pub fn card() -> CardDefinition {
    // Rules 700.4, 603.6c, 603.10a: judged as the permanent last existed.
    let leaves = Trigger::AnyOf(vec![
        Trigger::dies(ObjectFilter::attached_self()),
        Trigger::On(
            EventFilter::leaves_battlefield(ObjectFilter::attached_self()).to(FilterZone::Exile),
        ),
    ]);
    CardDefinition::instant(ASHNODS_INTERVENTION, "Ashnod's Intervention", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 0),
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::GainAbility(Box::new(
                    Ability::triggered(leaves, vec![], Effect::ReturnToHand(Objects::This))
                        .with_text("When this creature dies or is put into exile from the battlefield, return it to its owner's hand."),
                )),
                until_end_of_turn: true,
            },
        ]),
    )
}
