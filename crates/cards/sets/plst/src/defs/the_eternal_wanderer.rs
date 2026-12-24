use crate::helpers::*;
use crate::ids::THE_ETERNAL_WANDERER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Eternal Wanderer: No more than one creature can attack The Eternal Wanderer each combat.
// +1: Exile up to one target artifact or creature. Return that card to the battlefield under its owner's control at the beginning of that player's next end step.
// 0: Create a 2/2 white Samurai creature token with double strike.
// −4: For each player, choose a creature that player controls. Each player sacrifices all creatures they control not chosen this way.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        THE_ETERNAL_WANDERER,
        "The Eternal Wanderer",
        "{4}{W}{W}",
        "",
        5,
    )
    .with_subtypes(&[])
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MaxAttackersEachCombat(1),
    }))
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(artifact_or_creature()).optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // The exiled card follows the target (rule 603.7c); "that
                // player" is its owner, fixed now.
                Effect::Delayed {
                    at: DelayedAt::NextEndStepOf(PlayerRef::OwnerOfTarget(0)),
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
        .with_text("+1: Exile up to one target artifact or creature. Return that card to the battlefield under its owner's control at the beginning of that player's next end step."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::create_tokens(token("one", token_ids::SAMURAI_2_2_WHITE_DOUBLE_STRIKE), 1),
        )
        .with_text("0: Create a 2/2 white Samurai creature token with double strike."),
    )
    .with_ability(
        Ability::loyalty(
            -4,
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::creature().controlled_by_that_player(),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }),
                }.named("chosen"),
                Effect::sacrifice_by(Objects::Matching(
                    ObjectFilter::creature().other_than(Objects::named("chosen")),
                ), PlayerRef::EachPlayer),
            ]),
        )
        .with_text("−4: For each player, choose a creature that player controls. Each player sacrifices all creatures they control not chosen this way."),
    )
}
