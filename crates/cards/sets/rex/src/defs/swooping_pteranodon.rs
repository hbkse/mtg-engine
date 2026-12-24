use crate::helpers::*;
use crate::ids::SWOOPING_PTERANODON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Swooping Pteranodon: Flying, haste
// Whenever this creature or another Dinosaur you control with flying enters, gain control of target creature an opponent controls until end of turn. Untap that creature. It gains flying and haste until end of turn. At the beginning of the next end step, target land deals 3 damage to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWOOPING_PTERANODON,
        "Swooping Pteranodon",
        "{3}{R}{W}",
        &["Dinosaur"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent()
                    .subtype("Dinosaur")
                    .with_keyword(Keyword::Flying)
                    .you_control(),
            ])),
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                // Rule 603.3d: the land is chosen as the delayed trigger is
                // put on the stack; "that creature" follows it among the
                // targets.
                Effect::delayed_targeting(
                    DelayedAt::NextEndStep,
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Land),
                    )],
                    Effect::DealDamage {
                        from: Objects::Target(0),
                        to: DamageTo::Target(1),
                        amount: Amount::Fixed(3),
                    },
                ),
            ]),
        )
        .with_text("Whenever this creature or another Dinosaur you control with flying enters, gain control of target creature an opponent controls until end of turn. Untap that creature. It gains flying and haste until end of turn. At the beginning of the next end step, target land deals 3 damage to that creature."),
    )
}
