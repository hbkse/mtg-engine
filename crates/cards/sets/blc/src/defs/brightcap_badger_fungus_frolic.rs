use crate::helpers::*;
use crate::ids::BRIGHTCAP_BADGER_FUNGUS_FROLIC;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Brightcap Badger: Each Fungus and Saproling you control has "{T}: Add {G}."
// At the beginning of your end step, create a 1/1 green Saproling creature token.
// // Fungus Frolic: Create two 1/1 green Saproling creature tokens. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    let saprolings = |n| Effect::create_tokens(token("blc", token_ids::SAPROLING), n);
    CardDefinition::creature(
        BRIGHTCAP_BADGER_FUNGUS_FROLIC,
        "Brightcap Badger",
        "{3}{G}",
        &["Badger", "Druid"],
        3,
        4,
    )
    // Rule 109.2: any permanent with either subtype.
    .with_ability(have(
        ObjectFilter::permanent()
            .subtype("Fungus")
            .subtype("Saproling")
            .you_control(),
        mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
        ),
    ))
    .with_ability(
        Ability::triggered(Trigger::your_end_step(), vec![], saprolings(1)).with_text(
            "At the beginning of your end step, create a 1/1 green Saproling creature token.",
        ),
    )
    .with_adventure(
        CardDefinition::instant(BRIGHTCAP_BADGER_FUNGUS_FROLIC, "Fungus Frolic", "{2}{G}")
            .with_subtypes(&["Adventure"])
            .spell(vec![], saprolings(2)),
    )
}
