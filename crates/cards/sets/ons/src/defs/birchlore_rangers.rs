use crate::helpers::*;
use crate::ids::BIRCHLORE_RANGERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Birchlore Rangers: Tap two untapped Elves you control: Add one mana of any color.
// Morph {G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIRCHLORE_RANGERS,
        "Birchlore Rangers",
        "{G}",
        &["Elf", "Druid", "Ranger"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![Cost::tap_matching(of_type("Elf").you_control(), 2)],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
    .with_ability(Ability::morph("{G}"))
}
