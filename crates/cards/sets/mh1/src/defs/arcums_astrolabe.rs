use crate::helpers::*;
use crate::ids::ARCUMS_ASTROLABE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Arcum's Astrolabe: ({S} can be paid with one mana from a snow source.)
// When this artifact enters, draw a card.
// {1}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ARCUMS_ASTROLABE, "Arcum's Astrolabe", "{S}")
        .with_supertype(Supertype::Snow)
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(Ability::mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
