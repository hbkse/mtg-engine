use crate::helpers::*;
use crate::ids::ANGEL_OF_DELIVERANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Angel of Deliverance: Flying
// Delirium — Whenever this creature deals damage, if there are four or more card types among cards in your graveyard, exile target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_DELIVERANCE,
        "Angel of Deliverance",
        "{6}{W}{W}",
        &["Angel"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 120.4d: once for all the damage dealt at the same time.
        Ability::triggered_if(
            Trigger::On(
                EventFilter::new(EventKind::SourceDealtDamage).source(ObjectFilter::attached_self()),
            ),
            delirium(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("Delirium — Whenever this creature deals damage, if there are four or more card types among cards in your graveyard, exile target creature an opponent controls."),
    )
}
