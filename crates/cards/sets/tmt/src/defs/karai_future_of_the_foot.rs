use crate::helpers::*;
use crate::ids::KARAI_FUTURE_OF_THE_FOOT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Karai, Future of the Foot: Sneak {2}{W}{B} (You may cast this spell for {2}{W}{B} if you also return an unblocked attacker you control to hand during the declare blockers step. She enters tapped and attacking.)
// Whenever Karai deals combat damage to a player, return target creature card from your graveyard to your hand. If her sneak cost was paid this turn, instead return that card to the battlefield.
pub fn card() -> CardDefinition {
    // Sneak is only cast in your declare blockers step, so paid this turn
    // is entered this turn.
    let sneaked_this_turn = Condition::All(vec![
        Condition::AlternativeCostPaid(AlternativeCost::Sneak),
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().entered_zone_this_turn(),
        },
    ]);
    CardDefinition::creature(
        KARAI_FUTURE_OF_THE_FOOT,
        "Karai, Future of the Foot",
        "{1}{W}{B}",
        &["Human", "Ninja"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::sneak("{2}{W}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::if_else(
                sneaked_this_turn,
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        )
        .with_text("Whenever Karai deals combat damage to a player, return target creature card from your graveyard to your hand. If her sneak cost was paid this turn, instead return that card to the battlefield."),
    )
}
