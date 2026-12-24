use crate::ids::RIPTIDE_CHIMERA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Riptide Chimera: Flying
// At the beginning of your upkeep, return an enchantment you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIPTIDE_CHIMERA,
        "Riptide Chimera",
        "{2}{U}",
        &["Chimera"],
        3,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                    1,
                ).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("At the beginning of your upkeep, return an enchantment you control to its owner's hand."),
    )
}
