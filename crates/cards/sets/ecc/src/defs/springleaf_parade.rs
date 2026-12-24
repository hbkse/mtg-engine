use crate::helpers::*;
use crate::ids::SPRINGLEAF_PARADE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Springleaf Parade: When this enchantment enters, create X 1/1 colorless Shapeshifter creature tokens with changeling. (They're every creature type.)
// Creature tokens you control have "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPRINGLEAF_PARADE, "Springleaf Parade", "{X}{G}{G}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ecc", token_ids::SHAPESHIFTER_1_1_COLORLESS),
                // Rule 107.3m: the X chosen for the spell it was.
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::ValueOfX,
                },
            ))
            .with_text("When this enchantment enters, create X 1/1 colorless Shapeshifter creature tokens with changeling."),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control().token(true),
            ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
        }))
}
