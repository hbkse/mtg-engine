use crate::ids::BONECRUSHER_GIANT_STOMP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bonecrusher Giant: Whenever this creature becomes the target of a spell, this creature deals 2 damage to that spell's controller.
// // Stomp: Damage can't be prevented this turn. Stomp deals 2 damage to any target. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONECRUSHER_GIANT_STOMP,
        "Bonecrusher Giant",
        "{2}{R}",
        &["Giant"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached_self())
                    .source(ObjectFilter::spell()),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever this creature becomes the target of a spell, this creature deals 2 damage to that spell's controller."),
    )
    .with_adventure(
        CardDefinition::instant(BONECRUSHER_GIANT_STOMP, "Stomp", "{1}{R}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    Effect::this_turn_only(StaticAbility::damage_cant_be_prevented()),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(2),
                    },
                ]),
            ),
    )
}
