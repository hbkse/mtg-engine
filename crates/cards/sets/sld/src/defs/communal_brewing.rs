use crate::helpers::*;
use crate::ids::COMMUNAL_BREWING;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Communal Brewing: When this enchantment enters, any number of target opponents each draw a card. Put an ingredient counter on this enchantment, then put an ingredient counter on it for each card drawn this way.
// Whenever you cast a creature spell, that creature enters with X additional +1/+1 counters on it, where X is the number of ingredient counters on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COMMUNAL_BREWING, "Communal Brewing", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent().any_number()],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::EachTargetPlayer,
                        count: Amount::Fixed(1),
                    }
                    .named("drawn"),
                    put_counters(Objects::This, named("ingredient"), 1),
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: named("ingredient"),
                        count: Amount::named("drawn"),
                    },
                ]),
            )
            .with_text("When this enchantment enters, any number of target opponents each draw a card. Put an ingredient counter on this enchantment, then put an ingredient counter on it for each card drawn this way."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Creature)),
                vec![],
                Effect::seq(vec![
                    // Rule 608.2h: X is the number on it now, or as it last
                    // existed, fixed before the spell gets the replacement
                    // effect (614.1c).
                    Effect::call_amount(
                        "ingredients",
                        Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("ingredient")),
                        },
                    ),
                    Effect::gain_ability(
                        Objects::Triggering,
                        Ability::Static(StaticAbility::EntersWithCounters {
                            filter: ObjectFilter::attached_self(),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::named("ingredients"),
                            condition: None,
                        }),
                    ),
                ]),
            )
            .with_text("Whenever you cast a creature spell, that creature enters with X additional +1/+1 counters on it, where X is the number of ingredient counters on this enchantment."),
        )
}
