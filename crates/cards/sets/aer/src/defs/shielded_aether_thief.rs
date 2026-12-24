use crate::ids::SHIELDED_AETHER_THIEF;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Shielded Aether Thief: Flash
// Whenever this creature blocks, you get {E} (an energy counter).
// {T}, Pay {E}{E}{E}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIELDED_AETHER_THIEF,
        "Shielded Aether Thief",
        "{1}{U}",
        &["Vedalken", "Rogue"],
        0,
        4,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::energy(PlayerRef::Controller, 1),
        )
        .with_text("Whenever this creature blocks, you get {E} (an energy counter)."),
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap, Cost::PayEnergy(3)], vec![], Effect::draw(1))
            .with_text("{T}, Pay {E}{E}{E}: Draw a card."),
    )
}
