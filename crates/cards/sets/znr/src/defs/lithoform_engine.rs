use crate::ids::LITHOFORM_ENGINE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lithoform Engine: {2}, {T}: Copy target activated or triggered ability you control. You may choose new targets for the copy.
// {3}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy.
// {4}, {T}: Copy target permanent spell you control. (The copy becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LITHOFORM_ENGINE, "Lithoform Engine", "{4}")
        .legendary()
        .with_ability(
            Ability::activated(
                cost("{2}"),
                vec![TargetSpec::own_stack_ability(false)],
                Effect::CopyAbility { target: Objects::Target(0) },
            )
            .with_text("{2}, {T}: Copy target activated or triggered ability you control. You may choose new targets for the copy."),
        )
        .with_ability(
            Ability::activated(
                cost("{3}"),
                vec![TargetSpec::object(
                    ObjectFilter::spell()
                        .any_type(&[CardType::Instant, CardType::Sorcery])
                        .you_control(),
                )],
                Effect::copy_spell(0),
            )
            .with_text("{3}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy."),
        )
        .with_ability(
            Ability::activated(
                cost("{4}"),
                vec![TargetSpec::object(
                    ObjectFilter::spell()
                        .any_type(&[
                            CardType::Artifact,
                            CardType::Creature,
                            CardType::Enchantment,
                            CardType::Planeswalker,
                            CardType::Battle,
                        ])
                        .you_control(),
                )],
                // Rule 707.10f: the copy becomes a token as it resolves.
                Effect::copy_spell_same_targets(0),
            )
            .with_text("{4}, {T}: Copy target permanent spell you control."),
        )
}

fn cost(mana: &str) -> Vec<Cost> {
    vec![Cost::Mana(ManaCost::parse(mana).unwrap()), Cost::Tap]
}
