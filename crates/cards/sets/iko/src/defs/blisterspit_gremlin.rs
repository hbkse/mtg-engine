use crate::helpers::*;
use crate::ids::BLISTERSPIT_GREMLIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Blisterspit Gremlin: {1}, {T}: This creature deals 1 damage to each opponent.
// Whenever you cast a noncreature spell, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLISTERSPIT_GREMLIN,
        "Blisterspit Gremlin",
        "{R}",
        &["Gremlin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            damage_each_opponent(1),
        )
        .with_text("{1}, {T}: This creature deals 1 damage to each opponent."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast a noncreature spell, untap this creature."),
    )
}
