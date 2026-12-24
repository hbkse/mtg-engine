use crate::helpers::*;
use crate::ids::MOX_DIAMOND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Mox Diamond: If this artifact would enter, you may discard a land card instead. If you do, put this artifact onto the battlefield. If you don't, put it into its owner's graveyard.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOX_DIAMOND, "Mox Diamond", "{0}")
        .with_ability(Ability::enters_only_if_you_may_discard(
            ObjectFilter::card_in_hand().with_type(CardType::Land),
        ))
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
