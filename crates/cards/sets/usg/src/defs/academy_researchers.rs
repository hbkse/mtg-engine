use crate::ids::ACADEMY_RESEARCHERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Academy Researchers: When this creature enters, you may put an Aura card from your hand onto the battlefield attached to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACADEMY_RESEARCHERS,
        "Academy Researchers",
        "{1}{U}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Controller),
            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Aura"),
            min: 0,
            max: 1,
            destination: CardDestination::BattlefieldAttachedToSource,
            rest: RestDestination::Stay,
            together: vec![],
        })
        .with_text("When this creature enters, you may put an Aura card from your hand onto the battlefield attached to this creature."),
    )
}
