use crate::helpers::*;
use crate::ids::SHIMMERWILDS_GROWTH;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ManaProduce, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Shimmerwilds Growth: Enchant land
// As this Aura enters, choose a color.
// Enchanted land is the chosen color.
// Whenever enchanted land is tapped for mana, its controller adds an additional one mana of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SHIMMERWILDS_GROWTH,
        "Shimmerwilds Growth",
        "{1}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    // Rules 105.3, 613.1e: the enchanted land is the chosen color.
    .with_ability(becomes(CharacteristicChanges {
        set_chosen_color: true,
        ..Default::default()
    }))
    .with_ability(
        // Rule 605.1b: a triggered mana ability; "its controller" is the
        // land's.
        Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::attached()),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOf(That::Triggering),
                effect: Box::new(Effect::produce(ManaProduce::ChosenColor { count: 1.into() })),
            },
        )
        .with_text("Whenever enchanted land is tapped for mana, its controller adds an additional one mana of the chosen color."),
    )
}
