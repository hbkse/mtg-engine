use crate::helpers::*;
use crate::ids::VODALIAN_KNIGHTS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Vodalian Knights: First strike
// This creature can't attack unless defending player controls an Island.
// When you control no Islands, sacrifice this creature.
// {U}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    let island = || ObjectFilter::permanent().subtype("Island");
    CardDefinition::creature(
        VODALIAN_KNIGHTS,
        "Vodalian Knights",
        "{1}{U}{U}",
        &["Merfolk", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(island()),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::State(Condition::Not(Box::new(control_at_least(island(), 1)))),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When you control no Islands, sacrifice this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{U}: This creature gains flying until end of turn."),
    )
}
