use crate::helpers::*;
use crate::ids::BODY_DROPPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Body Dropper: Whenever you sacrifice another creature, put a +1/+1 counter on this creature.
// {B}{R}, Sacrifice another creature: This creature gains menace until end of turn. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BODY_DROPPER,
        "Body Dropper",
        "{B}{R}",
        &["Devil", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(creatures_you_control().other()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you sacrifice another creature, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{R}"), Cost::SacrificeMatching(ObjectFilter::creature().other())],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Menace),
        )
        .with_text("{B}{R}, Sacrifice another creature: This creature gains menace until end of turn. (It can't be blocked except by two or more creatures.)"),
    )
}
