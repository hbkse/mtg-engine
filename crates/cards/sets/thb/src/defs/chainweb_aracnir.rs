use crate::ids::CHAINWEB_ARACNIR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chainweb Aracnir: Reach
// When this creature enters, it deals damage equal to its power to target creature with flying an opponent controls.
// Escape—{3}{G}{G}, Exile four other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
// This creature escapes with three +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHAINWEB_ARACNIR, "Chainweb Aracnir", "{G}", &["Spider"], 1, 2)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .with_keyword(Keyword::Flying)
                        .opponent_controls(),
                )],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("When this creature enters, it deals damage equal to its power to target creature with flying an opponent controls."),
        )
        .with_ability(Ability::escape("{3}{G}{G}", 4))
        .with_ability(Ability::escapes_with_counters(CounterKind::PlusOnePlusOne, 3))
}
