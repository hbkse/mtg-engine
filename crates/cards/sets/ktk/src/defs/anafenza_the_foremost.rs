use crate::helpers::*;
use crate::ids::ANAFENZA_THE_FOREMOST;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Anafenza, the Foremost: Whenever Anafenza attacks, put a +1/+1 counter on another target tapped creature you control.
// If a nontoken creature an opponent owns would die or a creature card not on the battlefield would be put into an opponent's graveyard, exile that card instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANAFENZA_THE_FOREMOST,
        "Anafenza, the Foremost",
        "{W}{B}{G}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                creatures_you_control().other().tapped(true),
            )],
            plus_one_counter_on(mtg_engine_core::effect::Objects::Target(0)),
        )
        .with_text("Whenever Anafenza attacks, put a +1/+1 counter on another target tapped creature you control."),
    )
    // Rule 614.1a: a nontoken creature an opponent owns, from the
    // battlefield (dying) or from anywhere else (a creature card).
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::in_zone(FilterZone::Any)
                .with_type(CardType::Creature)
                .owned_by(ControllerFilter::Opponent)
                .token(false),
        },
        instead: Instead::Exile,
    }))
}
