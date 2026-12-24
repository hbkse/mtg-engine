use crate::helpers::*;
use crate::ids::HAYWIRE_MITE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Haywire Mite: When this creature dies, you gain 2 life.
// {G}, Sacrifice this creature: Exile target noncreature artifact or noncreature enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAYWIRE_MITE, "Haywire Mite", "{1}", &["Insect"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_dies(Effect::gain_life(2))
                .with_text("When this creature dies, you gain 2 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{G}"), Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .not_type(CardType::Creature),
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .not_type(CardType::Creature),
                ]))],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("{G}, Sacrifice this creature: Exile target noncreature artifact or noncreature enchantment."),
        )
}
