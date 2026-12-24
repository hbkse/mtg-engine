use crate::helpers::*;
use crate::ids::CHROME_MOX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::target::ObjectFilter;

// Chrome Mox: Imprint — When this artifact enters, you may exile a nonartifact, nonland card from your hand.
// {T}: Add one mana of any of the exiled card's colors.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHROME_MOX, "Chrome Mox", "{0}")
.with_ability(Ability::when_enters(imprint_from_hand(ObjectFilter::card_in_hand().not_type(CardType::Artifact).not_type(CardType::Land))).with_text("Imprint — When this artifact enters, you may exile a nonartifact, nonland card from your hand."))
.with_ability(tap_mana_ability(Effect::produce(ManaProduce::any_combination_of_colors_of(Amount::Fixed(1), ObjectFilter::card_in_exile().exiled_with_source()))).with_text("{T}: Add one mana of any of the exiled card's colors."))
}
