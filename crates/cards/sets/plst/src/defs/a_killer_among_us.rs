use crate::helpers::*;
use crate::ids::A_KILLER_AMONG_US;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Deathtouch};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// A Killer Among Us: When this enchantment enters, create a 1/1 white Human creature token, a 1/1 blue Merfolk creature token, and a 1/1 red Goblin creature token. Then secretly choose Human, Merfolk, or Goblin.
// Sacrifice this enchantment, Reveal the creature type you chose: If target attacking creature token is the chosen type, put three +1/+1 counters on it and it gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(A_KILLER_AMONG_US, "A Killer Among Us", "{4}{G}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_together(vec![
                    Effect::create_tokens(token("mkm", token_ids::HUMAN_1_1_WHITE), 1),
                    Effect::create_tokens(token("mkm", token_ids::MERFOLK_1_1_BLUE), 1),
                    Effect::create_tokens(token("mkm", token_ids::GOBLIN_1_1_RED), 1),
                ]),
                // Rules 608.2d / 607.2d: linked to the activated ability's
                // "the chosen type".
                Effect::choose_creature_type_secretly(&["Human", "Merfolk", "Goblin"]),
            ]))
            .with_text("When this enchantment enters, create a 1/1 white Human creature token, a 1/1 blue Merfolk creature token, and a 1/1 red Goblin creature token. Then secretly choose Human, Merfolk, or Goblin."),
        )
        // Rule 608.2h: the chosen type of the sacrificed enchantment, as it
        // last existed.
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis, Cost::RevealChosenCreatureType],
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().token(true),
                )],
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().chosen_type(),
                    },
                    Effect::seq(vec![
                        Effect::PutCounters {
                            on: Objects::Target(0),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(3),
                        },
                        Effect::gain_keyword(Objects::Target(0), Deathtouch),
                    ]),
                ),
            )
            .with_text("Sacrifice this enchantment, Reveal the creature type you chose: If target attacking creature token is the chosen type, put three +1/+1 counters on it and it gains deathtouch until end of turn."),
        )
}
