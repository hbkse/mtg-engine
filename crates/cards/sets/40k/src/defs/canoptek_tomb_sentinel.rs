use crate::helpers::*;
use crate::ids::CANOPTEK_TOMB_SENTINEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Canoptek Tomb Sentinel: Vigilance
// Exile Cannon — When this creature enters from a graveyard, exile up to one target nonland permanent.
// Unearth {7} ({7}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CANOPTEK_TOMB_SENTINEL,
        "Canoptek Tomb Sentinel",
        "{4}",
        &["Insect"],
        4,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::enters(ObjectFilter::attached_self())
                    .with(EventPredicate::From(FilterZone::Graveyard)),
            ),
            vec![TargetSpec::object(nonland_permanent()).optional()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("Exile Cannon — When this creature enters from a graveyard, exile up to one target nonland permanent."),
    )
    .with_ability(Ability::unearth("{7}"))
}
