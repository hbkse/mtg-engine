use crate::helpers::*;
use crate::ids::SURLY_BADGERSAUR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Surly Badgersaur: Whenever you discard a creature card, put a +1/+1 counter on this creature.
// Whenever you discard a land card, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Whenever you discard a noncreature, nonland card, this creature fights up to one target creature you don't control.
pub fn card() -> CardDefinition {
    let you_discard =
        |filter: ObjectFilter| Trigger::On(EventFilter::discarded(Who::You).object(filter));
    let card = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(SURLY_BADGERSAUR, "Surly Badgersaur", "{3}{R}", &["Badger", "Dinosaur"], 3, 3)
        .with_ability(
            Ability::triggered(
                you_discard(card().with_type(CardType::Creature)),
                vec![],
                plus_one_counter_on(Objects::This),
            )
            .with_text("Whenever you discard a creature card, put a +1/+1 counter on this creature."),
        )
        .with_ability(
            Ability::triggered(
                you_discard(card().with_type(CardType::Land)),
                vec![],
                Effect::create_tokens(token("c20", token_ids::TREASURE), 1),
            )
            .with_text("Whenever you discard a land card, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
        )
        .with_ability(
            Ability::triggered(
                you_discard(card().not_type(CardType::Creature).not_type(CardType::Land)),
                vec![TargetSpec::object(opponents_creature()).optional()],
                Effect::Fight {
                    a: Objects::This,
                    b: Objects::Target(0),
                },
            )
            .with_text("Whenever you discard a noncreature, nonland card, this creature fights up to one target creature you don't control."),
        )
}
