use crate::ids::DANITHA_BENALIAS_HOPE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Danitha, Benalia's Hope: First strike, vigilance, lifelink. When Danitha enters, you may put an Aura or Equipment card from your hand or graveyard onto the battlefield attached to Danitha.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DANITHA_BENALIAS_HOPE,
        "Danitha, Benalia's Hope",
        "{4}{W}",
        &["Human", "Knight"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike, Keyword::Vigilance, Keyword::Lifelink])
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandAndGraveyard,
            filter: ObjectFilter::in_zone(FilterZone::Any)
                .subtype("Aura")
                .subtype("Equipment"),
            min: 0,
            max: 1,
            destination: CardDestination::BattlefieldAttachedToSource,
            rest: RestDestination::Stay,
            together: vec![],
        })
        .with_text("When Danitha enters, you may put an Aura or Equipment card from your hand or graveyard onto the battlefield attached to Danitha."),
    )
}
