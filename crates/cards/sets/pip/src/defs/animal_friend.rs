use crate::helpers::*;
use crate::ids::ANIMAL_FRIEND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Animal Friend: Enchant creature
// Enchanted creature has "Whenever this creature attacks, create a 1/1 green Squirrel creature token. Put a +1/+1 counter on that token for each Aura and Equipment attached to this creature other than Animal Friend."
pub fn card() -> CardDefinition {
    CardDefinition::aura(ANIMAL_FRIEND, "Animal Friend", "{1}{G}", ObjectFilter::creature()).with_ability(have(
        ObjectFilter::attached(),
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("pip", token_ids::SQUIRREL), 1).named("created"),
                Effect::PutCounters {
                    on: Objects::named("created"),
                    counter: CounterKind::PlusOnePlusOne,
                    // Rules 201.5a / 608.2h: the Aura that granted this isn't
                    // counted; if the creature has left, those last attached.
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::AttachedWhenItLeft(
                            ObjectFilter::permanent()
                                .subtype("Aura")
                                .subtype("Equipment")
                                .except(ObjectFilter::permanent().granting_source()),
                        ),
                    },
                },
            ]),
        )
        .with_text("Whenever this creature attacks, create a 1/1 green Squirrel creature token. Put a +1/+1 counter on that token for each Aura and Equipment attached to this creature other than Animal Friend."),
    ))
}
