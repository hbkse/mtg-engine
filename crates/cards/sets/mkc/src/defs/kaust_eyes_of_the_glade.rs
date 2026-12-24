use crate::helpers::*;
use crate::ids::KAUST_EYES_OF_THE_GLADE;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, TargetSpec};

// Kaust, Eyes of the Glade: Whenever a creature you control that was turned face up this turn deals combat damage to a player, draw a card.
// {T}: Turn target face-down attacking creature you control face up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAUST_EYES_OF_THE_GLADE,
        "Kaust, Eyes of the Glade",
        "{R/W}{G}",
        &["Dryad", "Detective"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().events_this_turn(
                    EventFilter::new(EventKind::TurnedFaceUp),
                    EventRole::Object,
                ),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control that was turned face up this turn deals combat damage to a player, draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                creatures_you_control().face_down(true).attacking(),
            )],
            Effect::TurnFaceUp(Objects::Target(0)),
        )
        .with_text("{T}: Turn target face-down attacking creature you control face up."),
    )
}
