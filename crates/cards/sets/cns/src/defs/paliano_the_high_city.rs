use crate::helpers::*;
use crate::ids::PALIANO_THE_HIGH_CITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Paliano, the High City: Reveal this card as you draft it. The player to your right chooses a color, you choose another color, then the player to your left chooses a third color.
// {T}: Add one mana of any color chosen as you drafted cards named Paliano, the High City.
pub fn card() -> CardDefinition {
    // Our games don't begin with a draft, so no color was chosen as it was
    // drafted: the ability can be activated and adds no mana.
    CardDefinition::land(PALIANO_THE_HIGH_CITY, "Paliano, the High City")
        .legendary()
        .with_ability(refers_to_the_draft())
        .with_ability(
            tap_mana_ability(Effect::produce(ManaProduce::Fixed(vec![])))
                .with_text("{T}: Add one mana of any color chosen as you drafted cards named Paliano, the High City."),
        )
}
