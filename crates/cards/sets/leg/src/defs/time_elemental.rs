use crate::helpers::*;
use crate::ids::TIME_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Time Elemental: When this creature attacks or blocks, at end of combat, sacrifice it and it deals 5 damage to you.
// {2}{U}{U}, {T}: Return target permanent that isn't enchanted to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIME_ELEMENTAL,
        "Time Elemental",
        "{2}{U}",
        &["Elemental"],
        0,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            // Rule 511.2: "at end of combat" is a delayed trigger that
            // triggers as the end of combat step begins. The damage is
            // dealt even if it has already left (608.2h: as it last
            // existed).
            Effect::Delayed {
                at: DelayedAt::EndOfCombat,
                effect: Box::new(Effect::seq(vec![
                    Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::Controller),
                        amount: Amount::Fixed(5),
                    },
                ])),
                targets: vec![],
                this_turn: false,
            },
        )
        .with_text("When this creature attacks or blocks, at end of combat, sacrifice it and it deals 5 damage to you."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{U}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().enchanted(false))],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{2}{U}{U}, {T}: Return target permanent that isn't enchanted to its owner's hand."),
    )
}
