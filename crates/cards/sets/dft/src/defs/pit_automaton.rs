use crate::helpers::*;
use crate::ids::PIT_AUTOMATON;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Pit Automaton: Defender
// {T}: Add {C}{C}. Spend this mana only to activate abilities.
// {2}, {T}: When you next activate an exhaust ability that isn't a mana ability this turn, copy it. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIT_AUTOMATON,
        "Pit Automaton",
        "{2}",
        &["Construct"],
        0,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Colorless; 2]),
        restriction: Some(ManaRestriction {
            equip_abilities: false,
            spells: None,
            abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any)),
            other_costs: false,
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
    .with_ability(
        // Rules 603.7b-c / 702.177a: a delayed trigger for the next exhaust
        // ability (not a mana ability) activated this turn.
        Ability::activated(
            vec![Cost::Mana(cost("{2}")), Cost::Tap],
            vec![],
            Effect::Delayed {
                at: DelayedAt::NextTime(Box::new(Trigger::On(EventFilter::exhaust_activated(
                    Who::You,
                    false,
                )))),
                effect: Box::new(Effect::CopyAbility { target: Objects::TriggeringOther }),
                targets: vec![],
                this_turn: true,
            },
        )
        .with_text("{2}, {T}: When you next activate an exhaust ability that isn't a mana ability this turn, copy it. You may choose new targets for the copy."),
    )
}
