use crate::helpers::*;
use crate::ids::ZOPANDREL_HUNGER_DOMINUS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Zopandrel, Hunger Dominus: Reach
// At the beginning of each combat, double the power and toughness of each creature you control until end of turn.
// {G/P}{G/P}, Sacrifice two other creatures: Put an indestructible counter on Zopandrel. ({G/P} can be paid with either {G} or 2 life.)
pub fn card() -> CardDefinition {
    let other_creature = || Cost::SacrificeMatching(creatures_you_control().other());
    CardDefinition::creature(
        ZOPANDREL_HUNGER_DOMINUS,
        "Zopandrel, Hunger Dominus",
        "{5}{G}{G}",
        &["Phyrexian", "Horror"],
        4,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            vec![],
            Effect::double_power_toughness(Objects::Matching(creatures_you_control())),
        )
        .with_text("At the beginning of each combat, double the power and toughness of each creature you control until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G/P}{G/P}"), other_creature(), other_creature()],
            vec![],
            put_counters(Objects::This, named("indestructible"), 1),
        )
        .with_text("{G/P}{G/P}, Sacrifice two other creatures: Put an indestructible counter on Zopandrel."),
    )
}
