use crate::ids::MELIRA_THE_LIVING_CURE;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Melira, the Living Cure: If you would get one or more poison counters, instead you get one poison counter and you can't get additional poison counters this turn.
// Exile Melira: Choose another target creature or artifact. When it's put into a graveyard this turn, return that card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MELIRA_THE_LIVING_CURE,
        "Melira, the Living Cure",
        "{G}{W}",
        &["Human", "Scout"],
        3,
        3,
    )
    .legendary()
    // Rule 614.1a: the number becomes one, and then (part of the same
    // replacement) "you can't get poison counters" this turn (122.1f).
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put_on_players(
            Some(CounterKind::poison()),
            Who::Any,
            Who::You,
        ),
        instead: Instead::Exactly {
            count: Amount::Fixed(1),
            then: Some(Box::new(Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::cant_get_counters(Who::You, Some(CounterKind::poison())),
            ))),
        },
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::ExileThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Creature, CardType::Artifact])
                    .other(),
            )],
            // Rules 603.7b / 603.6c: a delayed trigger lasting this turn,
            // which finds the card in the graveyard.
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .this_turn(),
        )
        .with_text("Exile Melira: Choose another target creature or artifact. When it's put into a graveyard this turn, return that card to the battlefield under its owner's control."),
    )
}
