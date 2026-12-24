use crate::helpers::*;
use crate::ids::ATHREOS_SHROUD_VEILED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Athreos, Shroud-Veiled: Indestructible
// As long as your devotion to white and black is less than seven, Athreos isn't a creature.
// At the beginning of your end step, put a coin counter on another target creature.
// Whenever a creature with a coin counter on it dies or is put into exile, return that card to the battlefield under your control.
pub fn card() -> CardDefinition {
    let coin = || ObjectFilter::creature().with_counter(named("coin"));
    CardDefinition::creature(
        ATHREOS_SHROUD_VEILED,
        "Athreos, Shroud-Veiled",
        "{4}{W}{B}",
        &["God"],
        4,
        7,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::White, Color::Black], 7))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            put_counters(Objects::Target(0), named("coin"), 1),
        )
        .with_text("At the beginning of your end step, put a coin counter on another target creature."),
    )
    .with_ability(
        // The card is judged as it last existed.
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::dies(coin()),
                Trigger::On(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Battlefield)
                        .to(FilterZone::Exile)
                        .object(coin()),
                ),
            ]),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::Triggering,
                owner_controls: false,
                under: Some(PlayerRef::Controller),
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("Whenever a creature with a coin counter on it dies or is put into exile, return that card to the battlefield under your control."),
    )
}
