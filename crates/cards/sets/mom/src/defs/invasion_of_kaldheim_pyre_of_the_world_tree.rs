use crate::helpers::*;
use crate::ids::INVASION_OF_KALDHEIM_PYRE_OF_THE_WORLD_TREE;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Invasion of Kaldheim: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, exile all cards from your hand, then draw that many cards. Until the end of your next turn, you may play cards exiled this way.
// // Pyre of the World Tree: Discard a land card: This enchantment deals 2 damage to any target.
// Whenever you discard a land card, exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_KALDHEIM_PYRE_OF_THE_WORLD_TREE,
        "Invasion of Kaldheim",
        "{3}{R}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::exile(Objects::Matching(ObjectFilter::card_in_hand().you_own())).named("exiled"),
            // Rule 608.2c: the exiled cards are what may be played, not the
            // ones drawn.
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("exiled"),
            },
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfYourNextTurn,
                free: false,
                cast_only: false,
                terms: Default::default(),
            },
        ]))
        .with_text("When this Siege enters, exile all cards from your hand, then draw that many cards. Until the end of your next turn, you may play cards exiled this way."),
    )
    .with_back_face(
        CardDefinition::enchantment(
            INVASION_OF_KALDHEIM_PYRE_OF_THE_WORLD_TREE,
            "Pyre of the World Tree",
            "",
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::activated(
                vec![Cost::DiscardMatching(
                    ObjectFilter::card_in_hand().with_type(CardType::Land),
                )],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("Discard a land card: This enchantment deals 2 damage to any target."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::discarded(Who::You)
                        .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land)),
                ),
                vec![],
                may_play_top(1, None, PlayUntil::EndOfTurn),
            )
            .with_text("Whenever you discard a land card, exile the top card of your library. You may play that card this turn."),
        ),
    )
}
