use crate::helpers::*;
use crate::ids::KINGPIN_WILSON_FISK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Kingpin, Wilson Fisk: Menace
// Whenever you sacrifice Kingpin or another creature, create two Treasure tokens. This ability triggers only once each turn. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINGPIN_WILSON_FISK,
        "Kingpin, Wilson Fisk",
        "{3}{B}",
        &["Human", "Villain"],
        3,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::On(EventFilter::new(EventKind::Sacrificed).by(Who::You).object(
                ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::creature().other(),
                ]),
            )),
            vec![],
            Effect::create_tokens(token("msc", token_ids::TREASURE), 2),
        )
        .with_text("Whenever you sacrifice Kingpin or another creature, create two Treasure tokens. This ability triggers only once each turn."),
    )
}
