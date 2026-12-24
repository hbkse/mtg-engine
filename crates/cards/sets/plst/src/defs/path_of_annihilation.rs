use crate::helpers::*;
use crate::ids::PATH_OF_ANNIHILATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Path of Annihilation: Devoid (This card has no color.)
// When this enchantment enters, create two 0/1 colorless Eldrazi Spawn creature tokens with "Sacrifice this token: Add {C}."
// Eldrazi you control have "{T}: Add one mana of any color."
// Whenever you cast a creature spell with mana value 7 or greater, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PATH_OF_ANNIHILATION, "Path of Annihilation", "{3}{G}")
        .devoid()
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 2))
            .with_text("When this enchantment enters, create two 0/1 colorless Eldrazi Spawn creature tokens with \"Sacrifice this token: Add {C}.\""),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent().subtype("Eldrazi").you_control(),
            ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .min_mana_value(7),
                ),
                vec![],
                Effect::gain_life(4),
            )
            .with_text("Whenever you cast a creature spell with mana value 7 or greater, you gain 4 life."),
        )
}
