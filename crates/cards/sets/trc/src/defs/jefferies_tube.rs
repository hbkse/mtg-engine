use crate::helpers::*;
use crate::ids::JEFFERIES_TUBE;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jefferies Tube: {2}, {T}: Put two charge counters on target artifact.
// {3}, {T}: Target creature you control can't be blocked this turn.
// {4}, {T}: Draw a card. You may put a land card from your hand onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JEFFERIES_TUBE, "Jefferies Tube", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                put_counters(Objects::Target(0), named("charge"), 2),
            )
            .with_text("{2}, {T}: Put two charge counters on target artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::object(creatures_you_control())],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text("{3}, {T}: Target creature you control can't be blocked this turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand()
                            .you_own()
                            .with_type(CardType::Land),
                        min: 0,
                        max: 1,
                        destination: CardDestination::BattlefieldTapped,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            )
            .with_text("{4}, {T}: Draw a card. You may put a land card from your hand onto the battlefield tapped."),
        )
}
