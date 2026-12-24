use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

/// A 0/1 colorless Goblin Construct artifact creature token with "This token
/// can't block" and "At the beginning of your upkeep, this token deals 1
/// damage to you."
pub fn token() -> CardDefinition {
    creature("Goblin Construct", &[], &["Goblin", "Construct"], 0, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your upkeep, this creature deals 1 damage to you."),
        )
}
