use crate::helpers::*;
use crate::ids::NULLMAGE_ADVOCATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nullmage Advocate: {T}: Return two target cards from an opponent's graveyard to their hand. Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NULLMAGE_ADVOCATE, "Nullmage Advocate", "{2}{G}", &["Insect", "Druid"], 2, 3)
    .with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().opponent_controls()).exactly(Amount::Fixed(2)), TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact).with_type(CardType::Enchantment)).separate_word()], Effect::seq(vec![return_opponents_targeted_cards(), Effect::Destroy(Objects::Target(2))])).with_text("{T}: Return two target cards from an opponent's graveyard to their hand. Destroy target artifact or enchantment."))
}
