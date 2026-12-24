use crate::helpers::*;
use crate::ids::ELROND_MOON_READER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elrond, Moon-Reader: Whenever you activate an ability of a creature, draw a card. This ability triggers only once each turn.
// {5}{U}{U}: Exile up to two other target nonland permanents you control. Return those cards to the battlefield under their owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let other_nonland = || TargetSpec::object(nonland_permanent().you_control().other()).optional();
    // "Those cards": the targets, as the cards they became in exile (603.7c).
    let return_target = |i: usize| Effect::PutOntoBattlefield {
        what: Objects::Target(i),
        owner_controls: true,
        tapped: false,
        counters: vec![],
        under: None,
        attached_to: None,
    };
    CardDefinition::creature(
        ELROND_MOON_READER,
        "Elrond, Moon-Reader",
        "{2}{U}",
        &["Elf", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_once_per_turn(
            // Mana abilities are activated too (rule 605.3a); they resolve
            // as they're activated (605.3b).
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::You)
                        .source(ObjectFilter::creature()),
                ),
                Trigger::mana_ability_resolves(ObjectFilter::creature().you_control()),
            ]),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you activate an ability of a creature, draw a card. This ability triggers only once each turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{U}{U}")],
            vec![other_nonland(), other_nonland()],
            Effect::seq(vec![
                Effect::exile(Objects::EachTarget),
                at_next_end_step(Effect::seq(vec![return_target(0), return_target(1)])),
            ]),
        )
        .with_text("{5}{U}{U}: Exile up to two other target nonland permanents you control. Return those cards to the battlefield under their owner's control at the beginning of the next end step."),
    )
}
