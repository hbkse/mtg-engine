use crate::helpers::*;
use crate::ids::EVIL_REAWAKENED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Evil Reawakened: Return target creature card from your graveyard to the battlefield with two additional +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EVIL_REAWAKENED, "Evil Reawakened", "{4}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            tapped: false,
            counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(2))],
            under: None,
            attached_to: None,
        },
    )
}
