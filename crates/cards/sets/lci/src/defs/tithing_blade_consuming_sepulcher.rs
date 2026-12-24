use crate::helpers::*;
use crate::ids::TITHING_BLADE_CONSUMING_SEPULCHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Tithing Blade: When this artifact enters, each opponent sacrifices a creature of their choice.
// Craft with creature {4}{B} ({4}{B}, Exile this artifact, Exile a creature you control or a creature card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Consuming Sepulcher: At the beginning of your upkeep, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TITHING_BLADE_CONSUMING_SEPULCHER, "Tithing Blade", "{1}{B}")
        .with_ability(
            Ability::when_enters(Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            })
            .with_text("When this artifact enters, each opponent sacrifices a creature of their choice."),
        )
        .with_ability(craft_with("creature", CardType::Creature, "{4}{B}"))
        .with_back_face(
            CardDefinition::artifact(TITHING_BLADE_CONSUMING_SEPULCHER, "Consuming Sepulcher", "")
                .with_color_indicator(&[Color::Black])
                .with_ability(
                    Ability::triggered(Trigger::your_upkeep(), vec![], drain(1))
                        .with_text("At the beginning of your upkeep, each opponent loses 1 life and you gain 1 life."),
                ),
        )
}
