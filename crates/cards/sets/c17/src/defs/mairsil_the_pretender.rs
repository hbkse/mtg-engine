use crate::helpers::*;
use crate::ids::MAIRSIL_THE_PRETENDER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mairsil, the Pretender: When Mairsil enters, you may exile an artifact or creature card from your hand or graveyard and put a cage counter on it.
// Mairsil has all activated abilities of all cards you own in exile with cage counters on them. You may activate each of those abilities only once each turn.
pub fn card() -> CardDefinition {
    let cage = || CounterKind::Named("cage".into());
    let artifact_or_creature_in =
        |zone| ObjectFilter::in_zone(zone).any_type(&[CardType::Artifact, CardType::Creature]);
    CardDefinition::creature(
        MAIRSIL_THE_PRETENDER,
        "Mairsil, the Pretender",
        "{1}{U}{B}{R}",
        &["Human", "Wizard"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandAndGraveyard,
                filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    artifact_or_creature_in(FilterZone::Hand),
                    artifact_or_creature_in(FilterZone::Graveyard),
                ]),
                min: 0,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("caged"),
            put_counters(Objects::named("caged"), cage(), 1),
        ]))
        .with_text("When Mairsil enters, you may exile an artifact or creature card from your hand or graveyard and put a cage counter on it."),
    )
    // Rules 613.1f / 602.5b: each instance, once each turn.
    .with_ability(Ability::Static(
        StaticAbility::has_abilities_of(
            ObjectFilter::card_in_exile().you_own().with_counter(cage()),
            false,
        )
        .activated_only_once_each_turn(),
    ))
}
