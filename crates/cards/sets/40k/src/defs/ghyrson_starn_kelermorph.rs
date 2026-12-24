use crate::ids::GHYRSON_STARN_KELERMORPH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ghyrson Starn, Kelermorph: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Three Autostubs — Whenever another source you control deals exactly 1 damage to a permanent or player, Ghyrson Starn deals 2 damage to that permanent or player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GHYRSON_STARN_KELERMORPH, "Ghyrson Starn, Kelermorph", "{1}{U}{R}", &["Tyranid", "Human"], 3, 2)
        .legendary()
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            Ability::triggered(
                // Once for each permanent or player dealt damage.
                Trigger::On(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(ObjectFilter::in_zone(FilterZone::Any).you_control().other())
                        .with(EventPredicate::AmountAtLeast(1))
                        .with(EventPredicate::AmountAtMost(1)),
                ),
                vec![],
                // Whichever it was: the event is about only one of them.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![DamageTo::That(That::TriggeringOther), DamageTo::Players(PlayerRef::Triggering)]),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("Three Autostubs — Whenever another source you control deals exactly 1 damage to a permanent or player, Ghyrson Starn deals 2 damage to that permanent or player."),
        )
}
