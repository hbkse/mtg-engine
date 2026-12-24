use crate::ids::UTOPIA_SPRAWL;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Utopia Sprawl: Enchant Forest
// As this Aura enters, choose a color.
// Whenever enchanted Forest is tapped for mana, its controller adds an additional one mana of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UTOPIA_SPRAWL,
        "Utopia Sprawl",
        "{G}",
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .subtype("Forest"),
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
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
        .with_text("Whenever enchanted Forest is tapped for mana, its controller adds an additional one mana of the chosen color."),
    )
}
