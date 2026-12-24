use crate::ids::MARKET_FESTIVAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Market Festival: Enchant land
// Whenever enchanted land is tapped for mana, its controller adds an additional two mana in any combination of colors.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MARKET_FESTIVAL,
        "Market Festival",
        "{3}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    // Rules 605.1b / 106.12a / 106.1a: a triggered mana ability; the colors
    // are chosen as the land's mana ability is activated
    // (`AdditionalCost::TriggeredManaChoice`, two of them).
    .with_ability(
        Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::attached()),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOf(That::Triggering),
                effect: Box::new(Effect::produce(ManaProduce::any_combination(
                    Amount::Fixed(2),
                ))),
            },
        )
        .with_text("Whenever enchanted land is tapped for mana, its controller adds an additional two mana in any combination of colors."),
    )
}
