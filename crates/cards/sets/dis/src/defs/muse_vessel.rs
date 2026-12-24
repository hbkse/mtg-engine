use crate::helpers::*;
use crate::ids::MUSE_VESSEL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Muse Vessel: {3}, {T}: Target player exiles a card from their hand. Activate only as a sorcery.
// {1}: Choose a card exiled with this artifact. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MUSE_VESSEL, "Muse Vessel", "{4}")
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    // Rule 608.2d: the target player chooses their card.
                    Effect::choose_objects(
                        PlayerRef::Target(0),
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
                        1,
                    ).named("chosen"),
                    Effect::ExileWithSource(Objects::named("chosen")),
                ]),
            )
            .with_text("{3}, {T}: Target player exiles a card from their hand. Activate only as a sorcery."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile().exiled_with_source(),
                        1,
                    ).named("chosen"),
                    Effect::MayPlay {
                        what: Objects::named("chosen"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ]),
            )
            .with_text("{1}: Choose a card exiled with this artifact. You may play that card this turn."),
        )
}
