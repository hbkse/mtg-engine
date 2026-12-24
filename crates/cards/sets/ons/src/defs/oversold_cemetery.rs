use crate::helpers::*;
use crate::ids::OVERSOLD_CEMETERY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Oversold Cemetery: At the beginning of your upkeep, if you have four or more creature cards in your graveyard, you may return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OVERSOLD_CEMETERY, "Oversold Cemetery", "{1}{B}").with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: count(creature_card_in_your_graveyard()),
                n: 4,
            },
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            may(Effect::ReturnToHand(Objects::Target(0))),
        )
        .with_text("At the beginning of your upkeep, if you have four or more creature cards in your graveyard, you may return target creature card from your graveyard to your hand."),
    )
}
